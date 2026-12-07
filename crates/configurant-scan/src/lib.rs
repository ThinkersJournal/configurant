// SPDX-License-Identifier: MIT OR Apache-2.0
//! Scan assist for ConfigurAnt: find the environment variables a Rust project reads and propose schema
//! entries. Candidates come from the source text; a [`Resolver`] (a language server, see [`lsp`]) confirms
//! each resolves to `std::env`. The result is data: nothing is written, and a human accepts a proposal by
//! calling `configurant::schema_edit::add_value` with [`Proposal::to_new_value`].
//!
//! A scan that could not confirm every call says so ([`Proposals::is_partial`]); it never returns a short
//! list as if it were complete. A secret-looking name is proposed as `secret` with no default, and the
//! default seen beside it is dropped here, so no output path can carry it.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod lang;
pub mod lsp;
pub mod rust;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use configurant::schema_edit::NewValue;
use configurant::{Schema, ValueType};

pub use lang::{Language, UnknownLanguage};
pub use rust::{Api, Arg, Candidate};

/// Why a scan could not run. No variant carries file contents.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ScanError {
    /// A directory or source file under the root could not be read.
    #[error("{}: {reason}", path.display())]
    Io {
        /// The directory or file that failed.
        path: PathBuf,
        /// The operating system's error text.
        reason: String,
    },
    /// The language server failed.
    #[error("language server `{command}`: {reason}")]
    Server {
        /// The server's command.
        command: String,
        /// What went wrong with it.
        reason: String,
    },
}

/// Confirms what a call resolves to. `Ok(None)` means the server had no answer (yet).
pub trait Resolver {
    /// The file the definition at `file:line:col` (0-based, UTF-16 column) lives in, `/`-separated.
    fn definition(
        &mut self,
        file: &Path,
        text: &str,
        line: u32,
        col: u32,
    ) -> Result<Option<String>, ScanError>;
}

/// A place in the scanned tree (path relative to the root, 1-based line).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    /// Path of the file, relative to the scanned root.
    pub file: PathBuf,
    /// Line of the read, counting from 1.
    pub line: u32,
}

/// An environment variable the code reads that the schema does not declare.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Proposal {
    /// Name of the environment variable the code reads.
    pub env: String,
    /// Schema key guessed from the name (prefix removed); a human may prefer another.
    pub key: String,
    /// Every place in the tree that reads this variable.
    pub sites: Vec<Site>,
    /// A literal default seen beside the read; always `None` for a secret.
    pub default_seen: Option<String>,
    /// The name looks like it holds a secret, so no default is kept.
    pub secret: bool,
    /// A read fails without it (Python `os.environ[...]`) and no read gives a default.
    pub required: bool,
}

impl Proposal {
    /// The type and default a value of this name would get, from the literal seen beside the read.
    fn typed(&self) -> (ValueType, Option<toml::Value>) {
        match self.default_seen.as_deref() {
            Some("true") => (ValueType::Bool, Some(toml::Value::Boolean(true))),
            Some("false") => (ValueType::Bool, Some(toml::Value::Boolean(false))),
            Some(s) => match s.parse::<i64>() {
                Ok(i) => (ValueType::Int, Some(toml::Value::Integer(i))),
                Err(_) => (ValueType::String, Some(toml::Value::String(s.to_owned()))),
            },
            None => (ValueType::String, None),
        }
    }

    /// The schema type name of the proposal, for the report.
    pub fn type_name(&self) -> &'static str {
        self.typed().0.name()
    }

    /// What the report appends to a proposal that must not hold a default or must be set.
    pub fn mark(&self) -> &'static str {
        match (self.secret, self.required) {
            (true, true) => " (no default) (required)",
            (true, false) => " (no default)",
            (false, true) => " (required)",
            (false, false) => "",
        }
    }

    /// The value to hand to `schema_edit::add_value` once a human has accepted it.
    pub fn to_new_value(&self) -> NewValue {
        let first = &self.sites[0];
        let desc = format!(
            "read from the environment as {} ({}:{})",
            self.env,
            first.file.display().to_string().replace('\\', "/"),
            first.line
        );
        let (ty, default) = self.typed();
        let mut n = NewValue::new(&self.key, ty, &desc);
        n.env = Some(self.env.clone());
        n.default = default;
        n.secret = self.secret;
        n.required = self.required;
        n
    }
}

/// The outcome of a scan.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Proposals {
    /// New variables to consider, sorted by environment name.
    pub proposals: Vec<Proposal>,
    /// Reads whose name is not a plain string literal.
    pub dynamic: Vec<Site>,
    /// Calls the server says are not `std::env` (a function of the project's own).
    pub rejected: usize,
    /// Calls the server could not resolve: the scan is partial while this is not zero.
    pub unresolved: usize,
    /// Where those calls are, one entry per unresolved call.
    pub unresolved_sites: Vec<Site>,
    /// Env names the schema declares already.
    pub known: usize,
    /// Env names whose guessed key the schema uses for a different env: decide these by hand.
    pub conflicts: Vec<String>,
    /// Number of source files read.
    pub files: usize,
    /// Number of look-alike reads found in the text, before any was confirmed.
    pub candidates: usize,
    /// Which language was scanned.
    pub language: Language,
    /// Source files of the language that were not read: the scan is partial while this is not empty.
    pub skipped: Vec<PathBuf>,
}

impl Proposals {
    /// True when some call was unresolved or some file skipped, so variables may be missing.
    pub fn is_partial(&self) -> bool {
        self.unresolved > 0 || !self.skipped.is_empty()
    }
}

const SECRET_WORDS: [&str; 9] = [
    "password",
    "passwd",
    "secret",
    "token",
    "credential",
    "apikey",
    "api_key",
    "private_key",
    "dsn",
];

/// Does an env name look like it holds a secret?
pub fn looks_secret(env: &str) -> bool {
    let l = env.to_ascii_lowercase();
    SECRET_WORDS.iter().any(|w| l.contains(w)) || l.ends_with("_key") || l.ends_with("_auth")
}

fn guess_key(env: &str, prefix: Option<&str>) -> String {
    let name = prefix
        .and_then(|p| env.strip_prefix(p))
        .filter(|n| !n.is_empty())
        .unwrap_or(env)
        .to_ascii_lowercase();
    match name.split_once('_') {
        Some((a, b)) if !a.is_empty() && !b.is_empty() => format!("{a}.{b}"),
        _ => format!("app.{name}"),
    }
}

/// Scan the Rust sources under `root` and propose what `schema` lacks.
pub fn scan(
    root: &Path,
    schema: &Schema,
    resolver: &mut dyn Resolver,
) -> Result<Proposals, ScanError> {
    scan_lang(root, schema, resolver, Language::Rust)
}

/// [`scan`] for any supported language; `resolver` must be a server for it.
pub fn scan_lang(
    root: &Path,
    schema: &Schema,
    resolver: &mut dyn Resolver,
    lang: Language,
) -> Result<Proposals, ScanError> {
    let mut out = Proposals {
        language: lang,
        ..Proposals::default()
    };
    let mut by_env: BTreeMap<String, Proposal> = BTreeMap::new();
    let prefix = schema.project.env_prefix.as_deref();
    // Names some read raises on when unset, and names some read gives a default.
    let (mut raises, mut defaulted) = (BTreeSet::new(), BTreeSet::new());
    let (files, unsupported) = rust::walk(root, lang)?;
    out.skipped = unsupported
        .iter()
        .map(|f| f.strip_prefix(root).unwrap_or(f).to_path_buf())
        .collect();
    for file in files {
        let text = std::fs::read_to_string(&file).map_err(|e| ScanError::Io {
            path: file.clone(),
            reason: e.to_string(),
        })?;
        out.files += 1;
        let rel = file.strip_prefix(root).unwrap_or(&file).to_path_buf();
        for c in lang.candidates(&file, &text) {
            out.candidates += 1;
            let site = Site {
                file: rel.clone(),
                line: c.line + 1,
            };
            if c.api.is_function() {
                match resolver.definition(&file, &text, c.line, c.col)? {
                    Some(p) if lang.is_env_definition(&p) => {}
                    Some(_) => {
                        out.rejected += 1;
                        continue;
                    }
                    None => {
                        out.unresolved += 1;
                        out.unresolved_sites.push(site);
                        continue;
                    }
                }
            }
            let Arg::Literal(env) = c.arg else {
                out.dynamic.push(site);
                continue;
            };
            let secret = looks_secret(&env);
            if c.api == Api::PyEnvironItem {
                raises.insert(env.clone());
            }
            if c.default.is_some() {
                defaulted.insert(env.clone());
            }
            let p = by_env.entry(env.clone()).or_insert_with(|| Proposal {
                key: guess_key(&env, prefix),
                env,
                sites: Vec::new(),
                default_seen: None,
                secret,
                required: false,
            });
            p.sites.push(site);
            if !p.secret && p.default_seen.is_none() {
                p.default_seen = c.default;
            }
        }
    }
    for (env, mut p) in by_env {
        p.required = raises.contains(&env) && !defaulted.contains(&env);
        if schema
            .values()
            .iter()
            .any(|v| v.env.as_deref() == Some(&env))
        {
            out.known += 1;
        } else if schema.get(&p.key).is_some() {
            out.conflicts.push(env);
        } else {
            out.proposals.push(p);
        }
    }
    Ok(out)
}

/// Why accepting proposals failed. No variant carries a default.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum AcceptError {
    /// `accept` was asked for a variable that no proposal has.
    #[error("no proposal for `{env}`; {}", proposed_names(known))]
    Unknown {
        /// The name that was asked for.
        env: String,
        /// The names that are proposed.
        known: Vec<String>,
    },
    /// Adding the value to the schema text failed.
    #[error(transparent)]
    Edit(#[from] configurant::schema_edit::SchemaEditError),
}

/// The tail of the `Unknown` message: the names, or a plain statement that there are none.
fn proposed_names(known: &[String]) -> String {
    if known.is_empty() {
        "nothing is proposed".to_owned()
    } else {
        format!("proposed: {}", known.join(", "))
    }
}

impl Proposals {
    /// The schema text with the proposals for `envs` added; the caller writes it.
    pub fn accept(&self, schema_text: &str, envs: &[String]) -> Result<String, AcceptError> {
        let mut text = schema_text.to_owned();
        for env in envs {
            let p = self
                .proposals
                .iter()
                .find(|p| &p.env == env)
                .ok_or_else(|| AcceptError::Unknown {
                    env: env.clone(),
                    known: self.proposals.iter().map(|p| p.env.clone()).collect(),
                })?;
            text = configurant::schema_edit::add_value(&text, &p.to_new_value())?;
        }
        Ok(text)
    }

    /// A plain-text report. A default is shown only for a proposal that is not secret (a secret holds none).
    pub fn report(&self) -> String {
        use std::fmt::Write as _;
        let mut o = String::new();
        let at = |s: &Site| {
            format!(
                "{}:{}",
                s.file.display().to_string().replace('\\', "/"),
                s.line
            )
        };
        let _ = writeln!(
            o,
            "scanned {} files, {} candidate reads: {} proposed, {} already in the schema",
            self.files,
            self.candidates,
            self.proposals.len(),
            self.known
        );
        for p in &self.proposals {
            let _ = write!(
                o,
                "  {} -> {} ({}){}",
                p.env,
                p.key,
                p.type_name(),
                p.mark()
            );
            if let Some(d) = &p.default_seen {
                let _ = write!(o, " default {d}");
            }
            let sites: Vec<_> = p.sites.iter().map(at).collect();
            let _ = writeln!(o, " at {}", sites.join(", "));
        }
        for env in &self.conflicts {
            let _ = writeln!(
                o,
                "  {env}: its guessed key is already used for another variable; decide by hand"
            );
        }
        if !self.dynamic.is_empty() {
            let sites: Vec<_> = self.dynamic.iter().map(at).collect();
            let _ = writeln!(
                o,
                "reads with a computed name (not proposed): {}",
                sites.join(", ")
            );
        }
        if self.rejected > 0 {
            let _ = writeln!(
                o,
                "{} look-alike reads resolve to something other than the standard environment API (skipped)",
                self.rejected
            );
        }
        if !self.skipped.is_empty() {
            let files: Vec<_> = self
                .skipped
                .iter()
                .map(|f| f.display().to_string().replace('\\', "/"))
                .collect();
            let _ = writeln!(
                o,
                "PARTIAL: these files were not scanned (unsupported extension): {}",
                files.join(", ")
            );
        }
        if self.unresolved > 0 {
            let _ = writeln!(
                o,
                "PARTIAL: the language server could not resolve {} calls, so this list may be missing variables: {}",
                self.unresolved,
                self.unresolved_sites
                    .iter()
                    .map(at)
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        o
    }
}
