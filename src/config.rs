// SPDX-License-Identifier: MIT OR Apache-2.0
//! Loading: layer defaults, a file, the environment and the command line over a [`Schema`],
//! validate every input with a named error, and keep each value's whole history for `explain`.
//!
//! Inputs are passed in as data (file text, an environment map, an argument list), so a load is
//! a pure function of its inputs; only the `configurant` binary reads the process environment.

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

use crate::error::{ConfigError, Errors, Origin};
use crate::module::Modules;
use crate::schema::{MapDef, Schema, TableDef, ValueDef, Violation};
use crate::typo::suggestion;
use crate::value::{Row, Value, ValueType};

use redactant::PLACEHOLDER as REDACTED;

/// A source of values. Later layers in the order override earlier ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Layer {
    /// The schema's defaults.
    Default,
    /// The configuration file.
    File,
    /// Environment variables.
    Env,
    /// Command-line arguments.
    Cli,
    /// Secrets a source supplied ([`Loader::resolved`]); below the environment, which overrides it.
    Source,
}

/// The precedence order, lowest first: default < file < environment < command line. A load with
/// [`Loader::resolved`] values uses [`ORDER_WITH_SOURCES`] instead, which puts the source below the
/// environment; this order has no source layer, so it ignores them.
pub const DEFAULT_ORDER: [Layer; 4] = [Layer::Default, Layer::File, Layer::Env, Layer::Cli];

/// The order [`Loader::build`] uses: default < file < source < environment < command line.
pub const ORDER_WITH_SOURCES: [Layer; 5] = [
    Layer::Default,
    Layer::File,
    Layer::Source,
    Layer::Env,
    Layer::Cli,
];

struct Candidate {
    key: String,
    origin: Origin,
    value: Value,
}

/// Collects the inputs of one load.
pub struct Loader<'a> {
    schema: &'a Schema,
    modules: Option<&'a Modules>,
    file: Option<(String, String)>,
    env: BTreeMap<String, String>,
    cli: Vec<String>,
    resolved: BTreeMap<String, String>,
}

impl<'a> Loader<'a> {
    /// A loader over `schema` with no file, environment, arguments or modules yet.
    pub fn new(schema: &'a Schema) -> Self {
        Loader {
            schema,
            modules: None,
            file: None,
            env: BTreeMap::new(),
            cli: Vec::new(),
            resolved: BTreeMap::new(),
        }
    }

    /// The modules that values with a `provider` are checked by.
    pub fn modules(mut self, modules: &'a Modules) -> Self {
        self.modules = Some(modules);
        self
    }

    /// A TOML configuration file's text, and the name to show for it.
    pub fn file(mut self, name: &str, text: &str) -> Self {
        self.file = Some((name.to_owned(), text.to_owned()));
        self
    }

    /// Environment variables (the whole environment is fine: only declared names and unknown
    /// names under the schema's `env_prefix` matter).
    pub fn env(mut self, env: BTreeMap<String, String>) -> Self {
        self.env = env;
        self
    }

    /// Command-line arguments, without the program name.
    pub fn cli(mut self, args: Vec<String>) -> Self {
        self.cli = args;
        self
    }

    /// Secrets fetched from their sources, by key (the `configurant-secrets` crate does the fetching). Each
    /// key must be a `secret` value that declares a `source`; anything else is refused. They are checked
    /// and redacted like the same secret from the environment, which overrides them.
    pub fn resolved(mut self, values: BTreeMap<String, String>) -> Self {
        self.resolved = values;
        self
    }

    /// Layer in the standard order (with the source layer below the environment) and validate.
    pub fn build(&self) -> Result<Config, Errors> {
        self.build_with_order(&ORDER_WITH_SOURCES)
    }

    /// Layer in a given order, lowest precedence first. Exists so the precedence test can prove
    /// that it fails against an inverted order.
    pub fn build_with_order(&self, order: &[Layer]) -> Result<Config, Errors> {
        let mut errors = Vec::new();
        let default = self.default_candidates(&mut errors);
        let file = self.file_candidates(&mut errors);
        let env = self.env_candidates(&mut errors);
        let cli = self.cli_candidates(&mut errors);
        let source = self.source_candidates(&mut errors);

        let mut chains: BTreeMap<String, Vec<(Origin, Value)>> = BTreeMap::new();
        for layer in order {
            let batch = match layer {
                Layer::Default => &default,
                Layer::File => &file,
                Layer::Env => &env,
                Layer::Cli => &cli,
                Layer::Source => &source,
            };
            for c in batch {
                chains
                    .entry(c.key.clone())
                    .or_default()
                    .push((c.origin.clone(), c.value.clone()));
            }
        }
        for d in self.schema.values() {
            if d.required && !chains.contains_key(&d.key) {
                errors.push(ConfigError::MissingRequired { key: d.key.clone() });
            }
        }
        for key in self
            .schema
            .tables()
            .iter()
            .filter(|t| t.required)
            .map(|t| &t.key)
            .chain(
                self.schema
                    .maps()
                    .iter()
                    .filter(|m| m.required)
                    .map(|m| &m.key),
            )
        {
            if !chains.contains_key(key) {
                errors.push(ConfigError::MissingRequired { key: key.clone() });
            }
        }
        self.validate_across_keys(&chains, &mut errors);
        if !errors.is_empty() {
            return Err(Errors(errors));
        }
        Ok(Config {
            schema: self.schema.clone(),
            chains,
        })
    }

    /// Interface version 2: give each registered module every winning value that names it, at once, so a rule
    /// that compares keys (two ports that collide) can run.
    fn validate_across_keys(
        &self,
        chains: &BTreeMap<String, Vec<(Origin, Value)>>,
        errors: &mut Vec<ConfigError>,
    ) {
        let Some(modules) = self.modules else {
            return;
        };
        errors.extend(cross_key_errors(self.schema, modules, |key| {
            chains
                .get(key)
                .and_then(|c| c.last())
                .map(|(origin, value)| (origin.clone(), value))
        }));
    }

    /// The schema defaults. A default whose module is registered must pass it, like a value from any other layer;
    /// with no module registered it loads unchecked, as a default always has.
    fn default_candidates(&self, errors: &mut Vec<ConfigError>) -> Vec<Candidate> {
        let mut out = Vec::new();
        for d in self.schema.values() {
            let Some(v) = self.schema.default_of(&d.key) else {
                continue;
            };
            let module_absent = d
                .provider
                .as_ref()
                .is_some_and(|p| self.modules.and_then(|m| m.get(p)).is_none());
            if module_absent {
                out.push(Candidate {
                    key: d.key.clone(),
                    origin: Origin::Default,
                    value: v.clone(),
                });
            } else {
                self.accept(d, v.clone(), Origin::Default, &mut out, errors);
            }
        }
        out
    }

    fn file_candidates(&self, errors: &mut Vec<ConfigError>) -> Vec<Candidate> {
        let Some((name, text)) = &self.file else {
            return Vec::new();
        };
        if let Some(reason) = crate::too_large(text) {
            errors.push(ConfigError::FileParse {
                name: name.clone(),
                reason,
            });
            return Vec::new();
        }
        let mut table: toml::Table = match toml::from_str(text) {
            Ok(t) => t,
            Err(e) => {
                let line = e
                    .span()
                    .map(|s| {
                        format!(
                            " (line {})",
                            text[..s.start.min(text.len())].matches('\n').count() + 1
                        )
                    })
                    .unwrap_or_default();
                errors.push(ConfigError::FileParse {
                    name: name.clone(),
                    reason: format!("{}{line}", e.message()),
                });
                return Vec::new();
            }
        };
        // `config_version` belongs to the loader, not to the schema's values.
        if let Some(v) = table.remove("config_version") {
            let current = self.schema.project.config_version;
            let origin = Origin::File(name.clone());
            match v {
                toml::Value::Integer(n) if n == i64::from(current) => {}
                toml::Value::Integer(n) if (1..i64::from(current)).contains(&n) => {
                    errors.push(ConfigError::FileOutdated {
                        name: name.clone(),
                        found: n as u32,
                        current,
                    });
                    return Vec::new();
                }
                toml::Value::Integer(n) if n > i64::from(current) && n <= i64::from(u32::MAX) => {
                    errors.push(ConfigError::FileNewer {
                        name: name.clone(),
                        found: n as u32,
                        current,
                    });
                    return Vec::new();
                }
                other => errors.push(ConfigError::WrongType {
                    key: "config_version".into(),
                    expected: "a positive int no newer than the schema's",
                    found: other.type_str().into(),
                    origin,
                }),
            }
        }
        // Each mounted library keeps its own `config_version` under the mount name, read the same way.
        for mv in self.schema.mount_versions() {
            let Some(mounted) = table.get_mut(&mv.name).and_then(toml::Value::as_table_mut) else {
                continue;
            };
            let Some(v) = mounted.remove("config_version") else {
                continue;
            };
            // A table holding only the marker is not a setting of its own.
            if mounted.is_empty() {
                table.remove(&mv.name);
            }
            let current = mv.config_version;
            match v {
                toml::Value::Integer(n) if n == i64::from(current) => {}
                toml::Value::Integer(n) if (1..i64::from(current)).contains(&n) => {
                    errors.push(ConfigError::MountFileOutdated {
                        name: name.clone(),
                        mount: mv.name.clone(),
                        found: n as u32,
                        current,
                    });
                    return Vec::new();
                }
                toml::Value::Integer(n) if n > i64::from(current) && n <= i64::from(u32::MAX) => {
                    errors.push(ConfigError::MountFileNewer {
                        name: name.clone(),
                        mount: mv.name.clone(),
                        found: n as u32,
                        current,
                    });
                    return Vec::new();
                }
                other => errors.push(ConfigError::WrongType {
                    key: format!("{}.config_version", mv.name),
                    expected: "a positive int no newer than the fragment's",
                    found: other.type_str().into(),
                    origin: Origin::File(name.clone()),
                }),
            }
        }
        let mut out = Vec::new();
        self.flatten("", &table, name, &mut out, errors);
        out
    }

    fn flatten(
        &self,
        prefix: &str,
        table: &toml::Table,
        file: &str,
        out: &mut Vec<Candidate>,
        errors: &mut Vec<ConfigError>,
    ) {
        let origin = Origin::File(file.to_owned());
        for (k, v) in table {
            let path = if prefix.is_empty() {
                k.clone()
            } else {
                format!("{prefix}.{k}")
            };
            if let Some(t) = self.schema.table(&path) {
                self.accept_rows(t, v, file, out, errors);
                continue;
            }
            if let Some(m) = self.schema.map(&path) {
                self.accept_map(m, v, file, out, errors);
                continue;
            }
            let def = self.schema.get(&path);
            match (v, def) {
                (toml::Value::Table(_), Some(d)) => errors.push(ConfigError::WrongType {
                    key: path,
                    expected: d.ty.name(),
                    found: "table".into(),
                    origin: origin.clone(),
                }),
                (toml::Value::Table(t), None) if !t.is_empty() => {
                    self.flatten(&path, t, file, out, errors);
                }
                (_, None) => errors.push(self.unknown(path, origin.clone())),
                (_, Some(d)) if d.secret => errors.push(ConfigError::SecretInForbiddenSource {
                    key: path,
                    origin: origin.clone(),
                }),
                (leaf, Some(d)) => match Value::from_toml(d.ty, leaf) {
                    Err(found) => errors.push(ConfigError::WrongType {
                        key: path,
                        expected: d.ty.name(),
                        found: found.into(),
                        origin: origin.clone(),
                    }),
                    Ok(value) => self.accept(d, value, origin.clone(), out, errors),
                },
            }
        }
    }

    /// An array of tables from a file: every row is checked against the table's fields, and the whole
    /// array is kept only if every row is clean. Offending values are never echoed, only their type.
    fn accept_rows(
        &self,
        t: &TableDef,
        v: &toml::Value,
        file: &str,
        out: &mut Vec<Candidate>,
        errors: &mut Vec<ConfigError>,
    ) {
        let origin = Origin::File(file.to_owned());
        let wrong = |found: &str| ConfigError::WrongType {
            key: t.key.clone(),
            expected: "array of tables",
            found: found.into(),
            origin: origin.clone(),
        };
        let toml::Value::Array(items) = v else {
            errors.push(wrong(v.type_str()));
            return;
        };
        let before = errors.len();
        let mut rows = Vec::new();
        for (i, item) in items.iter().enumerate() {
            let toml::Value::Table(table) = item else {
                errors.push(wrong(item.type_str()));
                continue;
            };
            let at = format!("{}[{i}]", t.key);
            let mut row = Row::new();
            for (name, fv) in table {
                let path = format!("{at}.{name}");
                let Some(f) = t.field(name) else {
                    let known = t.fields.iter().map(|f| f.key.as_str());
                    errors.push(ConfigError::UnknownKey {
                        key: path,
                        suggestion: suggestion(name, known),
                        origin: origin.clone(),
                    });
                    continue;
                };
                match Value::from_toml(f.ty, fv) {
                    Err(found) => errors.push(ConfigError::WrongType {
                        key: path,
                        expected: f.ty.name(),
                        found: found.into(),
                        origin: origin.clone(),
                    }),
                    Ok(value) => {
                        let mut shown_as = f.clone();
                        shown_as.key = path;
                        match check_value(&shown_as, &value, None, &origin) {
                            Ok(()) => {
                                row.insert(name.clone(), value);
                            }
                            Err(e) => errors.push(e),
                        }
                    }
                }
            }
            for f in &t.fields {
                if table.contains_key(&f.key) {
                    continue;
                }
                match t.default_of(&f.key) {
                    Some(d) => {
                        row.insert(f.key.clone(), d.clone());
                    }
                    None if f.required => errors.push(ConfigError::MissingRequired {
                        key: format!("{at}.{}", f.key),
                    }),
                    None => {}
                }
            }
            rows.push(row);
        }
        if errors.len() == before {
            out.push(Candidate {
                key: t.key.clone(),
                origin,
                value: Value::Rows(rows),
            });
        }
    }

    /// A map from a file: arbitrary non-empty keys, every value of the map's type.
    fn accept_map(
        &self,
        m: &MapDef,
        v: &toml::Value,
        file: &str,
        out: &mut Vec<Candidate>,
        errors: &mut Vec<ConfigError>,
    ) {
        let origin = Origin::File(file.to_owned());
        let toml::Value::Table(table) = v else {
            errors.push(ConfigError::WrongType {
                key: m.key.clone(),
                expected: "map",
                found: v.type_str().into(),
                origin,
            });
            return;
        };
        let before = errors.len();
        let mut map = BTreeMap::new();
        for (k, ev) in table {
            if k.is_empty() {
                errors.push(ConfigError::EmptyMapKey {
                    key: m.key.clone(),
                    origin: origin.clone(),
                });
                continue;
            }
            match Value::from_toml(m.value_type, ev) {
                Ok(value) => {
                    map.insert(k.clone(), value);
                }
                Err(found) => errors.push(ConfigError::WrongType {
                    key: format!("{}.{k}", m.key),
                    expected: m.value_type.name(),
                    found: found.into(),
                    origin: origin.clone(),
                }),
            }
        }
        if errors.len() == before {
            out.push(Candidate {
                key: m.key.clone(),
                origin,
                value: Value::Map(map),
            });
        }
    }

    fn env_candidates(&self, errors: &mut Vec<ConfigError>) -> Vec<Candidate> {
        let mut out = Vec::new();
        let prefix = self.schema.project.env_prefix.as_deref();
        for (name, raw) in &self.env {
            let origin = Origin::Env(name.clone());
            match self
                .schema
                .values()
                .iter()
                .find(|d| d.env.as_deref() == Some(name.as_str()))
            {
                Some(d) => self.accept_text(d, raw, origin, &mut out, errors),
                None if prefix.is_some_and(|p| name.starts_with(p)) => {
                    let known = self.schema.values().iter().filter_map(|d| d.env.as_deref());
                    errors.push(ConfigError::UnknownKey {
                        key: name.clone(),
                        suggestion: suggestion(name, known),
                        origin,
                    });
                }
                None => {}
            }
        }
        out
    }

    fn source_candidates(&self, errors: &mut Vec<ConfigError>) -> Vec<Candidate> {
        let mut out = Vec::new();
        for (key, raw) in &self.resolved {
            let def = self.schema.get(key);
            let Some((def, declared)) = def.and_then(|d| Some((d, d.source.clone()?))) else {
                // Not a secret that names a source: refuse it rather than load a value nobody declared.
                errors.push(self.unknown(key.clone(), Origin::Source(format!("undeclared:{key}"))));
                continue;
            };
            self.accept_text(def, raw, Origin::Source(declared), &mut out, errors);
        }
        out
    }

    fn cli_candidates(&self, errors: &mut Vec<ConfigError>) -> Vec<Candidate> {
        let mut out = Vec::new();
        let args = &self.cli;
        let mut i = 0;
        while i < args.len() {
            let arg = &args[i];
            if !arg.starts_with("--") {
                // Never echo it: a positional argument could be a secret.
                errors.push(ConfigError::UnexpectedArgument { index: i });
                i += 1;
                continue;
            }
            let (name, inline) = match arg.split_once('=') {
                Some((n, v)) => (n, Some(v.to_owned())),
                None => (arg.as_str(), None),
            };
            i += 1;
            let origin = Origin::Cli(name.to_owned());
            let Some(def) = self
                .schema
                .values()
                .iter()
                .find(|d| d.flag.as_deref() == Some(name))
            else {
                let known = self
                    .schema
                    .values()
                    .iter()
                    .filter_map(|d| d.flag.as_deref());
                errors.push(ConfigError::UnknownKey {
                    key: name.to_owned(),
                    suggestion: suggestion(name, known),
                    origin,
                });
                continue;
            };
            let raw = match inline {
                Some(v) => v,
                None if def.ty == ValueType::Bool => "true".to_owned(),
                None if i < args.len() && !args[i].starts_with("--") => {
                    i += 1;
                    args[i - 1].clone()
                }
                None => {
                    errors.push(ConfigError::MissingCliValue {
                        flag: name.to_owned(),
                    });
                    continue;
                }
            };
            self.accept_text(def, &raw, origin, &mut out, errors);
        }
        out
    }

    fn accept_text(
        &self,
        def: &ValueDef,
        raw: &str,
        origin: Origin,
        out: &mut Vec<Candidate>,
        errors: &mut Vec<ConfigError>,
    ) {
        match Value::parse_text(def.ty, raw) {
            Some(value) => self.accept(def, value, origin, out, errors),
            None => errors.push(ConfigError::WrongType {
                key: def.key.clone(),
                expected: def.ty.name(),
                found: if def.secret {
                    REDACTED.into()
                } else {
                    format!("{raw:?}")
                },
                origin,
            }),
        }
    }

    /// Check a typed value against its definition and its module, and keep it if it passes.
    fn accept(
        &self,
        def: &ValueDef,
        value: Value,
        origin: Origin,
        out: &mut Vec<Candidate>,
        errors: &mut Vec<ConfigError>,
    ) {
        match check_value(def, &value, self.modules, &origin) {
            Ok(()) => out.push(Candidate {
                key: def.key.clone(),
                origin,
                value,
            }),
            Err(e) => errors.push(e),
        }
    }

    fn unknown(&self, key: String, origin: Origin) -> ConfigError {
        let known = self.schema.all_keys();
        ConfigError::UnknownKey {
            suggestion: suggestion(&key, known),
            key,
            origin,
        }
    }
}

/// Interface version 2: give each registered module the winning value of every key that names it, sorted by
/// key, and turn what it returns into errors. `winner` says where a key's value in force came from. Shared by
/// the loader and by [`crate::edit::Session`] so an edit meets the cross-key rules a load does.
pub(crate) fn cross_key_errors<'v>(
    schema: &Schema,
    modules: &Modules,
    winner: impl Fn(&str) -> Option<(Origin, &'v Value)>,
) -> Vec<ConfigError> {
    let mut errors = Vec::new();
    for name in modules.names() {
        let Some(module) = modules.get(name) else {
            continue;
        };
        let mut keyed: Vec<(&ValueDef, Origin, &Value)> = Vec::new();
        for d in schema.values() {
            if d.provider.as_deref() != Some(name) {
                continue;
            }
            if let Some((origin, value)) = winner(&d.key) {
                keyed.push((d, origin, value));
            }
        }
        keyed.sort_by(|a, b| a.0.key.cmp(&b.0.key));
        let values: Vec<(&str, &Value)> =
            keyed.iter().map(|(d, _, v)| (d.key.as_str(), *v)).collect();
        for (key, reason) in module.validate_all(&values) {
            let Some((def, origin, _)) = keyed.iter().find(|(d, _, _)| d.key == key) else {
                continue;
            };
            errors.push(ConfigError::ModuleRejected {
                key,
                module: name.to_owned(),
                reason: if def.secret { REDACTED.into() } else { reason },
                origin: origin.clone(),
            });
        }
    }
    errors
}

/// Check a typed value against its definition and, if the key has a provider, that module. Shared by
/// the loader and by [`crate::edit::Session`] so an edit meets exactly the rules a load does.
pub(crate) fn check_value(
    def: &ValueDef,
    value: &Value,
    modules: Option<&Modules>,
    origin: &Origin,
) -> Result<(), ConfigError> {
    let found = || {
        if def.secret {
            REDACTED.to_owned()
        } else {
            value.shown()
        }
    };
    match def.violation(value) {
        Some(Violation::OutOfRange) => {
            return Err(ConfigError::OutOfRange {
                key: def.key.clone(),
                found: found(),
                min: def.min,
                max: def.max,
                origin: origin.clone(),
            });
        }
        Some(Violation::NotAllowed) => {
            return Err(ConfigError::NotAllowed {
                key: def.key.clone(),
                found: found(),
                choices: def.choices.clone(),
                origin: origin.clone(),
            });
        }
        None => {}
    }
    if let Some(module) = &def.provider {
        match modules.and_then(|m| m.get(module)) {
            None => {
                return Err(ConfigError::ModuleMissing {
                    key: def.key.clone(),
                    module: module.clone(),
                });
            }
            Some(m) => {
                if let Err(reason) = m.validate_for(def, value) {
                    return Err(ConfigError::ModuleRejected {
                        key: def.key.clone(),
                        module: module.clone(),
                        reason: if def.secret { REDACTED.into() } else { reason },
                        origin: origin.clone(),
                    });
                }
            }
        }
    }
    Ok(())
}

/// A type that can be read out of a [`Value`].
pub trait FromValue: Sized {
    /// The type name used in the error when a value is of another type.
    const EXPECTED: &'static str;
    /// Convert a loaded value, or `None` if it is of another type.
    fn from_value(v: &Value) -> Option<Self>;
}

impl FromValue for String {
    const EXPECTED: &'static str = "string";
    fn from_value(v: &Value) -> Option<Self> {
        match v {
            Value::String(s) | Value::Enum(s) => Some(s.clone()),
            _ => None,
        }
    }
}

impl FromValue for i64 {
    const EXPECTED: &'static str = "int";
    fn from_value(v: &Value) -> Option<Self> {
        match v {
            Value::Int(i) => Some(*i),
            _ => None,
        }
    }
}

impl FromValue for f64 {
    const EXPECTED: &'static str = "float";
    fn from_value(v: &Value) -> Option<Self> {
        v.as_f64()
    }
}

impl FromValue for bool {
    const EXPECTED: &'static str = "bool";
    fn from_value(v: &Value) -> Option<Self> {
        match v {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }
}

impl FromValue for PathBuf {
    const EXPECTED: &'static str = "path";
    fn from_value(v: &Value) -> Option<Self> {
        match v {
            Value::Path(p) => Some(p.clone()),
            _ => None,
        }
    }
}

impl FromValue for Vec<String> {
    const EXPECTED: &'static str = "list";
    fn from_value(v: &Value) -> Option<Self> {
        match v {
            Value::List(l) => Some(l.clone()),
            _ => None,
        }
    }
}

/// A validated configuration with the history of every value.
pub struct Config {
    schema: Schema,
    chains: BTreeMap<String, Vec<(Origin, Value)>>,
}

impl Config {
    /// The schema this configuration was loaded against.
    pub fn schema(&self) -> &Schema {
        &self.schema
    }

    /// The winning value of `key`, if any layer set it. Read the value itself with
    /// [`ConfigValue::expose`]; formatting a `ConfigValue` of a secret key shows `<redacted>`.
    pub fn value(&self, key: &str) -> Option<ConfigValue<'_>> {
        let value = self.raw_value(key)?;
        let secret = self.schema.get(key).is_some_and(|d| d.secret);
        Some(ConfigValue { value, secret })
    }

    /// The winning value of `key`, raw: for this crate's own code, which already holds the secret flag.
    pub(crate) fn raw_value(&self, key: &str) -> Option<&Value> {
        self.chains.get(key).and_then(|c| c.last()).map(|(_, v)| v)
    }

    /// The rows of the array of tables `key`: empty if the file did not set it.
    pub fn rows(&self, key: &str) -> Result<&[Row], ConfigError> {
        if self.schema.table(key).is_none() {
            return Err(self.unknown_lookup(key));
        }
        match self.raw_value(key) {
            Some(Value::Rows(rows)) => Ok(rows),
            _ => Ok(&[]),
        }
    }

    /// The entries of the map `key`: `None` if the file did not set it.
    pub fn map(&self, key: &str) -> Result<Option<&BTreeMap<String, Value>>, ConfigError> {
        if self.schema.map(key).is_none() {
            return Err(self.unknown_lookup(key));
        }
        Ok(match self.raw_value(key) {
            Some(Value::Map(m)) => Some(m),
            _ => None,
        })
    }

    /// Typed access. An unknown key, an unset key and a wrong type are all named errors.
    pub fn get<T: FromValue>(&self, key: &str) -> Result<T, ConfigError> {
        if self.schema.get(key).is_none() {
            return Err(self.unknown_lookup(key));
        }
        let Some((origin, v)) = self.chains.get(key).and_then(|c| c.last()) else {
            return Err(ConfigError::NotSet {
                key: key.to_owned(),
            });
        };
        T::from_value(v).ok_or_else(|| ConfigError::WrongType {
            key: key.to_owned(),
            expected: T::EXPECTED,
            found: v.type_of().name().into(),
            origin: origin.clone(),
        })
    }

    /// Bind the winning values to a struct of the caller's own, by dotted key (`server.port` is the
    /// field `port` of the field `server`). Opt-in and generates nothing: the schema stays the source of
    /// truth and the struct is only a typed view. Unset keys are absent, and so is a table with nothing set under it: an `Option` field, or an
    /// `Option` of a struct, is `None`. A struct field that is not an `Option` needs `#[serde(default)]` if
    /// all of its keys can be unset.
    /// An error never carries a secret's value: if serde's message would contain one, it is withheld.
    pub fn deserialize<T: serde::de::DeserializeOwned>(&self) -> Result<T, ConfigError> {
        let mut root = toml::Table::new();
        let mut secrets: Vec<Value> = Vec::new();
        for key in self.schema.all_keys() {
            let v = self.raw_value(key);
            if let Some(v) = v.filter(|_| self.schema.get(key).is_some_and(|d| d.secret)) {
                secrets.push(v.clone());
            }
            // A table exists only once a value under it is set, so an unset branch is absent.
            let Some(v) = v else { continue };
            let mut parts: Vec<&str> = key.split('.').collect();
            let leaf = parts.pop().unwrap_or_default();
            let mut table = &mut root;
            for part in parts {
                table = table
                    .entry(part)
                    .or_insert_with(|| toml::Value::Table(toml::Table::new()))
                    .as_table_mut()
                    .expect("the schema rejects a key that is both a value and a table prefix");
            }
            table.insert(leaf.to_owned(), v.to_toml());
        }
        T::deserialize(toml::Value::Table(root)).map_err(|e| {
            let reason = e.to_string();
            ConfigError::Deserialize {
                reason: scrub(&secrets, &reason),
            }
        })
    }

    /// Where did this value come from, and what did it override? Secrets are redacted.
    pub fn explain(&self, key: &str) -> Result<Explanation, ConfigError> {
        let (ty, description, secret, restart) = if let Some(d) = self.schema.get(key) {
            (d.ty, &d.description, d.secret, d.restart)
        } else if let Some(t) = self.schema.table(key) {
            (ValueType::Table, &t.description, false, t.restart)
        } else if let Some(m) = self.schema.map(key) {
            (ValueType::Map, &m.description, false, m.restart)
        } else {
            return Err(self.unknown_lookup(key));
        };
        let chain = self.chains.get(key).map(Vec::as_slice).unwrap_or_default();
        Ok(Explanation {
            key: key.to_owned(),
            ty,
            description: description.clone(),
            secret,
            restart,
            source: self.schema.get(key).and_then(|d| d.source.clone()),
            privileged: self.schema.get(key).and_then(|d| d.privileged.clone()),
            chain: chain
                .iter()
                .enumerate()
                .map(|(i, (origin, v))| ExplainLine {
                    origin: origin.clone(),
                    shown: if secret { REDACTED.into() } else { v.shown() },
                    wins: i + 1 == chain.len(),
                })
                .collect(),
        })
    }

    fn unknown_lookup(&self, key: &str) -> ConfigError {
        let known = self.schema.all_keys();
        ConfigError::UnknownKey {
            key: key.to_owned(),
            suggestion: suggestion(key, known),
            origin: Origin::Lookup,
        }
    }
}

/// Withhold a message that quotes any of these secret values (raw or `Debug`-quoted), as a whole.
/// Redactant's scrubber refuses a form under four bytes, so such a form is matched here directly:
/// a short secret (a bool, a small number) over-redacts, it never leaks.
fn scrub(secrets: &[Value], message: &str) -> String {
    let mut scrubber = redactant::Scrubber::new();
    let mut short: Vec<String> = Vec::new();
    for form in secrets.iter().flat_map(Value::text_forms) {
        if scrubber
            .register(&redactant::Secret::new(form.clone()))
            .is_err()
        {
            short.push(form);
        }
    }
    if short.iter().any(|f| message.contains(f.as_str())) {
        format!("{REDACTED}: the message quoted a secret value")
    } else {
        scrubber.clean_or_drop(message)
    }
}

impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut map = f.debug_map();
        for (key, chain) in &self.chains {
            let secret = self.schema.get(key).is_some_and(|d| d.secret);
            let shown = match chain.last() {
                Some(_) if secret => REDACTED.to_owned(),
                Some((_, v)) => v.shown(),
                None => "<unset>".to_owned(),
            };
            map.entry(key, &format_args!("{shown}"));
        }
        map.finish()
    }
}

/// One layer that set a key.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ExplainLine {
    /// Which layer set it.
    pub origin: Origin,
    /// The value as shown (`<redacted>` for a secret).
    pub shown: String,
    /// This layer's value is the one in force.
    pub wins: bool,
}

/// The history of one value, lowest precedence first.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Explanation {
    /// The dotted key explained.
    pub key: String,
    /// The type the schema gives the key.
    pub ty: ValueType,
    /// The schema's description of the key.
    pub description: String,
    /// The schema marks it secret, so every shown value is redacted.
    pub secret: bool,
    /// Changing it needs a restart.
    pub restart: bool,
    /// The `<source>:<reference>` a secret declares (a reference, not a value).
    pub source: Option<String>,
    /// Why this port may be below 1024, when the schema key declares it.
    pub privileged: Option<String>,
    /// Every layer that set the key; empty if none did.
    pub chain: Vec<ExplainLine>,
}

/// The winning value of one key, as [`Config::value`] returns it. Formatting it with `Debug` or `Display`
/// shows `<redacted>` for a secret key; [`Self::expose`] is the named way to read the value itself.
#[derive(Clone, Copy)]
pub struct ConfigValue<'a> {
    value: &'a Value,
    secret: bool,
}

impl<'a> ConfigValue<'a> {
    /// The value itself, secret or not.
    pub fn expose(&self) -> &'a Value {
        self.value
    }

    /// The schema marks this key secret.
    pub fn is_secret(&self) -> bool {
        self.secret
    }

    /// Which type the value is.
    pub fn type_of(&self) -> ValueType {
        self.value.type_of()
    }
}

impl fmt::Debug for ConfigValue<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.secret {
            f.write_str(REDACTED)
        } else {
            fmt::Debug::fmt(self.value, f)
        }
    }
}

impl fmt::Display for ConfigValue<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.secret {
            f.write_str(REDACTED)
        } else {
            f.write_str(&self.value.shown())
        }
    }
}

impl fmt::Display for Explanation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({}): {}", self.key, self.ty.name(), self.description)?;
        if self.secret {
            write!(f, " [secret]")?;
            if let Some(src) = &self.source {
                write!(f, " [source: {src}]")?;
            }
        }
        if let Some(why) = &self.privileged {
            write!(f, " [privileged port allowed: {why}]")?;
        }
        if self.restart {
            write!(f, " [restart needed]")?;
        }
        if self.chain.is_empty() {
            return write!(f, "\n  not set");
        }
        for line in &self.chain {
            let mark = if line.wins { "  <- used" } else { "" };
            write!(f, "\n  {}: {}{mark}", line.origin, line.shown)?;
        }
        Ok(())
    }
}
