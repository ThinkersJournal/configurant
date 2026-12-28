// SPDX-License-Identifier: MIT OR Apache-2.0
//! Migrating configuration files between config versions, as data: the library returns the new
//! text and a list of changes; only a front end writes a file. Comments and layout survive.
//!
//! Every operation is reversible by construction (`rename`, a one-to-one `map_value`, a `drop` that names
//! the one value it removes), so a file can be carried back down. No error and no change line carries a value from the file.

use std::collections::BTreeMap;

use toml_edit::{DocumentMut, Item, Table, TableLike, Value as EditValue};

use crate::schema::{MountVersion, Op, Schema};

/// The result of a migration.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Migrated {
    /// The new file text.
    pub text: String,
    /// The version the text was at.
    pub from: u32,
    /// The version the text is at now.
    pub to: u32,
    /// What changed, as key names only (never a value).
    pub changes: Vec<String>,
}

/// Why a file could not be migrated. No variant carries a value from the file.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum MigrateError {
    /// The file is too large or is not valid TOML.
    #[error("configuration file: {reason}")]
    FileParse {
        /// The parser's message, with the line number when known.
        reason: String,
    },
    /// No version in the file and none given by the caller.
    #[error("the file has no `config_version`; say which version it is (`--from N`)")]
    VersionMissing,
    /// The version is not a positive integer.
    #[error("`config_version` must be a positive integer")]
    BadVersion,
    /// The file is ahead of the schema.
    #[error("the file is at config version {found}, newer than this schema's {current}")]
    Newer {
        /// The file's version.
        found: u32,
        /// The schema's version.
        current: u32,
    },
    /// The version asked for by a downgrade is 0 or above the file's.
    #[error(
        "cannot migrate to config version {target}: the file is at {found} and this schema is at {current}"
    )]
    BadTarget {
        /// The version asked for.
        target: u32,
        /// The file's version.
        found: u32,
        /// The schema's version.
        current: u32,
    },
    /// A key a step would write is already taken.
    #[error("`{key}` already exists, so the rename onto it would lose one of the two")]
    DestinationExists {
        /// The key already present.
        key: String,
    },
    /// A step needs a string (or a plain value) at a key that holds something else.
    #[error("`{key}` holds a {found}; this migration maps strings")]
    WrongType {
        /// The key concerned.
        key: String,
        /// The TOML type found there.
        found: &'static str,
    },
    /// A value is not in the mapping but is one it produces.
    #[error(
        "`{key}` already holds a value this migration produces, so it could not be carried back"
    )]
    Ambiguous {
        /// The key concerned.
        key: String,
    },
    /// A `drop` step found a different string than the one it removes.
    #[error(
        "`{key}` holds a value other than the one this migration drops, so dropping it would lose data"
    )]
    DropMismatch {
        /// The key concerned.
        key: String,
    },
    /// A mounted fragment's section is ahead of the fragment.
    #[error(
        "`{mount}` is at config version {found} in the file, newer than the fragment's {current}"
    )]
    MountNewer {
        /// The mount name.
        mount: String,
        /// The version that section records.
        found: u32,
        /// The fragment's version.
        current: u32,
    },
    /// The section's version marker is not a positive integer.
    #[error("`{mount}.config_version` must be a positive integer")]
    BadMountVersion {
        /// The mount name.
        mount: String,
    },
    /// The schema has no fragment mounted under that name.
    #[error("no mounted fragment is named `{mount}`")]
    UnknownMount {
        /// The name asked for.
        mount: String,
    },
    /// The version asked for by a mount downgrade is 0 or above the section's.
    #[error(
        "cannot carry `{mount}` to config version {target}: the file is at {found} and the fragment is at {current}"
    )]
    BadMountTarget {
        /// The mount name.
        mount: String,
        /// The version asked for.
        target: u32,
        /// The version the section records.
        found: u32,
        /// The fragment's version.
        current: u32,
    },
}

impl Schema {
    /// Carry a file up to the schema's `config_version`. `from` names the version of a file that has no
    /// `config_version` of its own (a version in the file wins).
    pub fn migrate(&self, text: &str, from: Option<u32>) -> Result<Migrated, MigrateError> {
        let mut doc = parse(text)?;
        let current = self.project.config_version;
        let found = match (file_version(&doc)?, from) {
            (Some(v), _) | (None, Some(v)) => v,
            (None, None) => return Err(MigrateError::VersionMissing),
        };
        if found == 0 {
            return Err(MigrateError::BadVersion);
        }
        if found > current {
            return Err(MigrateError::Newer { found, current });
        }
        let mut changes = Vec::new();
        for step in &self.migrations()[(found as usize - 1)..(current as usize - 1)] {
            for op in &step.ops {
                apply(&mut doc, op, false, step.from, step.to, &mut changes)?;
            }
        }
        // Each mounted library's options carry their own version under the mount name.
        for mv in self.mount_versions() {
            mount_up(&mut doc, mv, &mut changes)?;
        }
        Ok(finish(doc, text, found, current, changes))
    }

    /// Carry one mounted library's options in a file back down to its config version `to` (the application's
    /// own version is not touched; `migrate_back` does that).
    pub fn migrate_mount_back(
        &self,
        text: &str,
        mount: &str,
        to: u32,
    ) -> Result<Migrated, MigrateError> {
        let mv = self
            .mount_versions()
            .iter()
            .find(|m| m.name == mount)
            .ok_or_else(|| MigrateError::UnknownMount {
                mount: mount.to_owned(),
            })?;
        let mut doc = parse(text)?;
        let current = mv.config_version;
        let found = mount_file_version(&doc, mount)?.ok_or(MigrateError::VersionMissing)?;
        if found > current {
            return Err(MigrateError::MountNewer {
                mount: mount.to_owned(),
                found,
                current,
            });
        }
        if to == 0 || to > found {
            return Err(MigrateError::BadMountTarget {
                mount: mount.to_owned(),
                target: to,
                found,
                current,
            });
        }
        let mut changes = Vec::new();
        for step in mv.migrations[(to as usize - 1)..(found as usize - 1)]
            .iter()
            .rev()
        {
            for op in step.ops.iter().rev() {
                apply(&mut doc, op, true, step.to, step.from, &mut changes)?;
            }
        }
        if changes.is_empty() && found == to {
            return Ok(Migrated {
                text: text.to_owned(),
                from: found,
                to,
                changes,
            });
        }
        set_mount_version(&mut doc, mount, to);
        Ok(Migrated {
            text: doc.to_string(),
            from: found,
            to,
            changes,
        })
    }

    /// Carry a versioned file back down to config version `to`.
    pub fn migrate_back(&self, text: &str, to: u32) -> Result<Migrated, MigrateError> {
        let mut doc = parse(text)?;
        let current = self.project.config_version;
        let found = file_version(&doc)?.ok_or(MigrateError::VersionMissing)?;
        if found > current {
            return Err(MigrateError::Newer { found, current });
        }
        if to == 0 || to > found {
            return Err(MigrateError::BadTarget {
                target: to,
                found,
                current,
            });
        }
        let mut changes = Vec::new();
        for step in self.migrations()[(to as usize - 1)..(found as usize - 1)]
            .iter()
            .rev()
        {
            for op in step.ops.iter().rev() {
                apply(&mut doc, op, true, step.to, step.from, &mut changes)?;
            }
        }
        Ok(finish(doc, text, found, to, changes))
    }
}

/// One migration a front end can offer for a file, as [`Schema::migration_choices`] lists them; each is one
/// form of `configurant migrate`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum MigrationChoice {
    /// Carry the file, and every mounted library's options, up to the current versions.
    Up,
    /// The same, for a file with no `config_version`, reading it as this version (`--from`).
    UpFrom(u32),
    /// Carry the file back down to this version (`--to`).
    Back(u32),
    /// Carry one mounted library's options back down (`--mount-to`).
    MountBack {
        /// The mount name.
        mount: String,
        /// The version to carry back to.
        to: u32,
    },
}

impl std::fmt::Display for MigrationChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MigrationChoice::Up => f.write_str("carry the file up to the current version"),
            MigrationChoice::UpFrom(n) => {
                write!(f, "carry the file up, reading it as config version {n}")
            }
            MigrationChoice::Back(n) => write!(f, "carry the file back to config version {n}"),
            MigrationChoice::MountBack { mount, to } => {
                write!(f, "carry `{mount}` back to config version {to}")
            }
        }
    }
}

impl Schema {
    /// The migrations that apply to `text`: [`MigrationChoice::Up`] first when anything in it is behind,
    /// then the ways back, newest first. An empty file has none. A file ahead of the schema is an error.
    pub fn migration_choices(&self, text: &str) -> Result<Vec<MigrationChoice>, MigrateError> {
        let doc = parse(text)?;
        let current = self.project.config_version;
        let found = file_version(&doc)?;
        if let Some(found) = found
            && found > current
        {
            return Err(MigrateError::Newer { found, current });
        }
        let mut behind = found.is_some_and(|v| v < current);
        let mut mounts = Vec::new();
        for mv in self.mount_versions() {
            let Some(at) = mount_file_version(&doc, &mv.name)? else {
                continue;
            };
            if at > mv.config_version {
                return Err(MigrateError::MountNewer {
                    mount: mv.name.clone(),
                    found: at,
                    current: mv.config_version,
                });
            }
            behind |= at < mv.config_version;
            mounts.extend((1..at).rev().map(|to| MigrationChoice::MountBack {
                mount: mv.name.clone(),
                to,
            }));
        }
        let mut choices = Vec::new();
        match found {
            Some(found) => {
                if behind {
                    choices.push(MigrationChoice::Up);
                }
                choices.extend((1..found).rev().map(MigrationChoice::Back));
            }
            // No marker: the file loads as current, but it may be an old one.
            None if !doc.as_table().is_empty() => {
                if behind {
                    choices.push(MigrationChoice::Up);
                }
                choices.extend((1..current).map(MigrationChoice::UpFrom));
            }
            None => {}
        }
        choices.extend(mounts);
        Ok(choices)
    }

    /// Run one choice. Changes nothing: the caller writes [`Migrated::text`] after asking.
    pub fn migrate_choice(
        &self,
        text: &str,
        choice: &MigrationChoice,
    ) -> Result<Migrated, MigrateError> {
        match choice {
            // A version in the file wins; a file with none is taken as current, so only its mounts move.
            MigrationChoice::Up => self.migrate(text, Some(self.project.config_version)),
            MigrationChoice::UpFrom(n) => self.migrate(text, Some(*n)),
            MigrationChoice::Back(to) => self.migrate_back(text, *to),
            MigrationChoice::MountBack { mount, to } => self.migrate_mount_back(text, mount, *to),
        }
    }
}

fn parse(text: &str) -> Result<DocumentMut, MigrateError> {
    if let Some(reason) = crate::too_large(text) {
        return Err(MigrateError::FileParse { reason });
    }
    text.parse::<DocumentMut>().map_err(|e| {
        // The parser's message, never the offending line: that line may hold a secret.
        let line = e
            .span()
            .map(|s| {
                format!(
                    " (line {})",
                    text[..s.start.min(text.len())].matches('\n').count() + 1
                )
            })
            .unwrap_or_default();
        MigrateError::FileParse {
            reason: format!("{}{line}", e.message()),
        }
    })
}

fn file_version(doc: &DocumentMut) -> Result<Option<u32>, MigrateError> {
    match doc.get("config_version") {
        None => Ok(None),
        Some(item) => item
            .as_integer()
            .and_then(|n| u32::try_from(n).ok())
            .filter(|n| *n >= 1)
            .map(Some)
            .ok_or(MigrateError::BadVersion),
    }
}

/// The version a file records for the mounted library `name`: `None` when the file has no table for it
/// (nothing to migrate), 1 when the table has no `config_version` (the fragment's first version).
fn mount_file_version(doc: &DocumentMut, name: &str) -> Result<Option<u32>, MigrateError> {
    let Some(table) = doc.get(name).and_then(Item::as_table_like) else {
        return Ok(None);
    };
    match table.get("config_version") {
        None => Ok(Some(1)),
        Some(item) => item
            .as_integer()
            .and_then(|n| u32::try_from(n).ok())
            .filter(|n| *n >= 1)
            .map(Some)
            .ok_or_else(|| MigrateError::BadMountVersion {
                mount: name.to_owned(),
            }),
    }
}

/// Record `version` under the mount's table, if the file still has one.
fn set_mount_version(doc: &mut DocumentMut, name: &str, version: u32) {
    let Some(table) = doc.get_mut(name).and_then(Item::as_table_like_mut) else {
        return;
    };
    let mut v = EditValue::from(i64::from(version));
    if let Some(old) = table.get("config_version").and_then(Item::as_value) {
        *v.decor_mut() = old.decor().clone();
    }
    table.insert("config_version", Item::Value(v));
}

/// Carry the mount's options up to the fragment's version. Nothing happens for a file that has no table
/// for the mount, or one already at the fragment's version.
fn mount_up(
    doc: &mut DocumentMut,
    mv: &MountVersion,
    changes: &mut Vec<String>,
) -> Result<(), MigrateError> {
    let Some(found) = mount_file_version(doc, &mv.name)? else {
        return Ok(());
    };
    let current = mv.config_version;
    if found > current {
        return Err(MigrateError::MountNewer {
            mount: mv.name.clone(),
            found,
            current,
        });
    }
    if found == current {
        return Ok(());
    }
    for step in &mv.migrations[(found as usize - 1)..(current as usize - 1)] {
        for op in &step.ops {
            apply(doc, op, false, step.from, step.to, changes)?;
        }
    }
    set_mount_version(doc, &mv.name, current);
    Ok(())
}

fn finish(
    mut doc: DocumentMut,
    original: &str,
    from: u32,
    to: u32,
    changes: Vec<String>,
) -> Migrated {
    if from == to && changes.is_empty() {
        return Migrated {
            text: original.to_owned(),
            from,
            to,
            changes,
        };
    }
    if from != to {
        let mut v = EditValue::from(i64::from(to));
        if let Some(old) = doc.get("config_version").and_then(Item::as_value) {
            *v.decor_mut() = old.decor().clone();
        }
        doc["config_version"] = Item::Value(v);
    }
    Migrated {
        text: doc.to_string(),
        from,
        to,
        changes,
    }
}

/// Apply one operation, or its inverse when `backward`. `a` -> `b` labels the direction of travel.
fn apply(
    doc: &mut DocumentMut,
    op: &Op,
    backward: bool,
    a: u32,
    b: u32,
    changes: &mut Vec<String>,
) -> Result<(), MigrateError> {
    match op {
        Op::Rename { from, to } => {
            let (from, to) = if backward { (to, from) } else { (from, to) };
            if rename(doc.as_table_mut(), from, to)? {
                changes.push(format!("{a} -> {b}: renamed `{from}` to `{to}`"));
            }
        }
        Op::Drop { key, value } => {
            if backward {
                if restore(doc.as_table_mut(), key, value)? {
                    changes.push(format!("{a} -> {b}: restored `{key}`"));
                }
            } else if drop_key(doc.as_table_mut(), key, value)? {
                changes.push(format!("{a} -> {b}: dropped `{key}`"));
            }
        }
        Op::MapValue { key, map } => {
            let map: BTreeMap<&str, &str> = if backward {
                map.iter().map(|(k, v)| (v.as_str(), k.as_str())).collect()
            } else {
                map.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()
            };
            if map_value(doc.as_table_mut(), key, &map)? {
                changes.push(format!("{a} -> {b}: changed the value of `{key}`"));
            }
        }
    }
    Ok(())
}

/// The table holding the last segment of `path`, if every segment before it is a table.
fn parent_of<'a>(root: &'a mut Table, path: &'a str) -> Option<(&'a mut dyn TableLike, &'a str)> {
    let (dirs, leaf) = path.rsplit_once('.').map_or(("", path), |(d, l)| (d, l));
    let mut cur: &mut dyn TableLike = root;
    if !dirs.is_empty() {
        for seg in dirs.split('.') {
            cur = cur.get_mut(seg)?.as_table_like_mut()?;
        }
    }
    Some((cur, leaf))
}

/// Move `from` to `to`. `Ok(false)` if `from` is not in the file.
fn rename(root: &mut Table, from: &str, to: &str) -> Result<bool, MigrateError> {
    let exists = |root: &mut Table, path: &str| {
        parent_of(root, path).is_some_and(|(t, leaf)| t.contains_key(leaf))
    };
    if !exists(root, from) {
        return Ok(false);
    }
    if exists(root, to) {
        return Err(MigrateError::DestinationExists { key: to.to_owned() });
    }
    // Take the entry out (keeping the comments around its key), then prune parents it emptied.
    let (parent, leaf) = parent_of(root, from).expect("checked above");
    let key_decor = parent
        .key_mut(leaf)
        .map(|k| k.leaf_decor().clone())
        .unwrap_or_default();
    let item = parent.remove(leaf).expect("checked above");

    insert_at(root, to, item, Some(key_decor))?;
    // Only now: a table that still holds the destination keeps its header and comments.
    prune(root, from);
    Ok(true)
}

/// Put `item` at `to`, making the tables on the way. A segment that is not a table is a collision.
fn insert_at(
    root: &mut Table,
    to: &str,
    item: Item,
    key_decor: Option<toml_edit::Decor>,
) -> Result<(), MigrateError> {
    let (dirs, new_leaf) = to.rsplit_once('.').map_or(("", to), |(d, l)| (d, l));
    let mut cur: &mut dyn TableLike = root;
    if !dirs.is_empty() {
        for seg in dirs.split('.') {
            if !cur.contains_key(seg) {
                let mut t = Table::new();
                t.set_implicit(true);
                cur.insert(seg, Item::Table(t));
            }
            cur = cur
                .get_mut(seg)
                .and_then(Item::as_table_like_mut)
                .ok_or_else(|| MigrateError::DestinationExists { key: to.to_owned() })?;
        }
    }
    cur.insert(new_leaf, item);
    if let (Some(decor), Some(mut k)) = (key_decor, cur.key_mut(new_leaf)) {
        *k.leaf_decor_mut() = decor;
    }
    Ok(())
}

/// Remove `key` if it holds exactly `value`. `Ok(false)` if the key is absent.
fn drop_key(root: &mut Table, key: &str, value: &str) -> Result<bool, MigrateError> {
    let Some((parent, leaf)) = parent_of(root, key) else {
        return Ok(false);
    };
    let Some(item) = parent.get(leaf) else {
        return Ok(false);
    };
    let Some(v) = item.as_value() else {
        return Err(MigrateError::WrongType {
            key: key.to_owned(),
            found: item.type_name(),
        });
    };
    match v.as_str() {
        Some(s) if s == value => {}
        Some(_) => {
            return Err(MigrateError::DropMismatch {
                key: key.to_owned(),
            });
        }
        None => {
            return Err(MigrateError::WrongType {
                key: key.to_owned(),
                found: v.type_name(),
            });
        }
    }
    parent.remove(leaf);
    prune(root, key);
    Ok(true)
}

/// Write `key = value` back. `Ok(false)` if the key already holds that value; any other value (or a
/// table in the way) is a collision.
fn restore(root: &mut Table, key: &str, value: &str) -> Result<bool, MigrateError> {
    if let Some(item) = parent_of(root, key).and_then(|(parent, leaf)| parent.get(leaf)) {
        return match item.as_value().and_then(EditValue::as_str) {
            Some(s) if s == value => Ok(false),
            _ => Err(MigrateError::DestinationExists {
                key: key.to_owned(),
            }),
        };
    }
    insert_at(root, key, Item::Value(EditValue::from(value)), None)?;
    Ok(true)
}

/// Remove tables along `path` that have become empty.
fn prune(root: &mut Table, path: &str) {
    let Some((dirs, _)) = path.rsplit_once('.') else {
        return;
    };
    let segs: Vec<&str> = dirs.split('.').collect();
    for depth in (1..=segs.len()).rev() {
        let joined = segs[..depth].join(".");
        let Some((parent, leaf)) = parent_of(root, &joined) else {
            return;
        };
        let empty = parent
            .get(leaf)
            .and_then(Item::as_table_like)
            .is_some_and(|t| t.is_empty());
        if !empty {
            return;
        }
        parent.remove(leaf);
    }
}

/// Replace the string at `key` through `map`. `Ok(false)` if the key is absent or its value is not
/// one the map moves.
fn map_value(
    root: &mut Table,
    key: &str,
    map: &BTreeMap<&str, &str>,
) -> Result<bool, MigrateError> {
    let Some((parent, leaf)) = parent_of(root, key) else {
        return Ok(false);
    };
    let Some(item) = parent.get_mut(leaf) else {
        return Ok(false);
    };
    let Some(old) = item.as_value() else {
        return Err(MigrateError::WrongType {
            key: key.to_owned(),
            found: item.type_name(),
        });
    };
    let Some(s) = old.as_str() else {
        return Err(MigrateError::WrongType {
            key: key.to_owned(),
            found: old.type_name(),
        });
    };
    match map.get(s) {
        Some(new) => {
            let mut v = EditValue::from(*new);
            *v.decor_mut() = old.decor().clone();
            *item = Item::Value(v);
            Ok(true)
        }
        // Not in the map, but equal to something the map produces: carrying it back would change it.
        None if map.values().any(|out| *out == s) => Err(MigrateError::Ambiguous {
            key: key.to_owned(),
        }),
        None => Ok(false),
    }
}
