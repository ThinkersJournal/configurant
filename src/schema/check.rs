// SPDX-License-Identifier: MIT OR Apache-2.0
//! The schema's self-checks: names, steps, defaults and migrations. Split from `schema.rs` (MOD-005, size); no
//! behaviour of its own.

use std::collections::BTreeSet;

use super::*;

/// Steps name real values, once each; a `when` reads a real value and makes exactly one test.
pub(super) fn check_steps(steps: &[Step], values: &[ValueDef]) -> Result<(), SchemaError> {
    let known = |k: &str| values.iter().any(|v| v.key == k);
    let mut ids = BTreeSet::new();
    let mut used = BTreeSet::new();
    for s in steps {
        let id_ok = !s.id.is_empty()
            && s.id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if !id_ok {
            return Err(SchemaError::BadStepId(s.id.clone()));
        }
        if !ids.insert(s.id.clone()) {
            return Err(SchemaError::DuplicateStep(s.id.clone()));
        }
        if s.title.trim().is_empty() {
            return Err(SchemaError::EmptyStepTitle(s.id.clone()));
        }
        for k in &s.keys {
            if !known(k) {
                return Err(SchemaError::StepUnknownKey {
                    step: s.id.clone(),
                    key: k.clone(),
                });
            }
            if !used.insert(k.clone()) {
                return Err(SchemaError::StepKeyTwice(k.clone()));
            }
        }
        if let Some(w) = &s.when {
            let bad = |reason: &str| SchemaError::BadWhen {
                step: s.id.clone(),
                reason: reason.into(),
            };
            if !known(&w.key) {
                return Err(bad("it reads a key that is not a value"));
            }
            let tests = usize::from(w.equals.is_some())
                + usize::from(w.not_equals.is_some())
                + usize::from(w.set.is_some());
            if tests != 1 {
                return Err(bad("it needs exactly one of equals, not_equals, set"));
            }
        }
    }
    Ok(())
}

pub(super) fn check_def(d: &ValueDef) -> Result<Option<Value>, SchemaError> {
    if d.secret && d.default.is_some() {
        return Err(SchemaError::SecretWithDefault(d.key.clone()));
    }
    if d.secret && d.flag.is_some() {
        return Err(SchemaError::SecretWithFlag(d.key.clone()));
    }
    if let Some(src) = &d.source {
        if !d.secret {
            return Err(SchemaError::SourceOnNonSecret(d.key.clone()));
        }
        if !matches!(src.split_once(':'), Some((n, r)) if !n.is_empty() && !r.is_empty()) {
            return Err(SchemaError::BadSource(d.key.clone()));
        }
    }
    match d.ty {
        ValueType::Enum if d.choices.is_empty() => {
            return Err(SchemaError::EnumNeedsChoices(d.key.clone()));
        }
        ValueType::Enum => {}
        _ if !d.choices.is_empty() => {
            return Err(SchemaError::ChoicesOnNonEnum(d.key.clone()));
        }
        _ => {}
    }
    if (d.min.is_some() || d.max.is_some()) && !matches!(d.ty, ValueType::Int | ValueType::Float) {
        return Err(SchemaError::RangeOnNonNumeric(d.key.clone()));
    }
    if let (Some(a), Some(b)) = (d.min, d.max)
        && a.cmp_bound(b) == Some(Ordering::Greater)
    {
        return Err(SchemaError::BadRange(d.key.clone()));
    }
    if let Some(reason) = &d.privileged {
        if reason.trim().is_empty() {
            return Err(SchemaError::EmptyPrivileged(d.key.clone()));
        }
        if d.provider.as_deref() != Some("ports") {
            return Err(SchemaError::PrivilegedWithoutPorts(d.key.clone()));
        }
    }
    if d.prompt.as_deref().is_some_and(|p| p.trim().is_empty()) {
        return Err(SchemaError::EmptyPrompt(d.key.clone()));
    }
    if d.section.as_deref().is_some_and(|s| s.trim().is_empty()) {
        return Err(SchemaError::EmptySection(d.key.clone()));
    }
    if d.hint.as_deref().is_some_and(|h| h.trim().is_empty()) {
        return Err(SchemaError::EmptyHint(d.key.clone()));
    }
    if let Some(text) = &d.example {
        if d.secret {
            return Err(SchemaError::SecretWithExample(d.key.clone()));
        }
        let bad = |reason: &str| SchemaError::BadExample {
            key: d.key.clone(),
            reason: reason.into(),
        };
        let v = Value::parse_text(d.ty, text)
            .ok_or_else(|| bad(&format!("not a valid {}", d.ty.name())))?;
        match d.violation(&v) {
            Some(Violation::OutOfRange) => return Err(bad("outside min/max")),
            Some(Violation::NotAllowed) => return Err(bad("not one of choices")),
            None => {}
        }
    }
    let Some(raw_default) = &d.default else {
        return Ok(None);
    };
    let bad = |reason: String| SchemaError::BadDefault {
        key: d.key.clone(),
        reason,
    };
    let v = Value::from_toml(d.ty, raw_default)
        .map_err(|found| bad(format!("expected {}, found {found}", d.ty.name())))?;
    match d.violation(&v) {
        Some(Violation::OutOfRange) => return Err(bad("outside min/max".into())),
        Some(Violation::NotAllowed) => return Err(bad("not one of choices".into())),
        None => {}
    }
    Ok(Some(v))
}

/// A table or map key joins the values' namespace: well-formed, not reserved, not repeated.
pub(super) fn claim_key(key: &str, keys: &mut BTreeSet<String>) -> Result<(), SchemaError> {
    check_key(key)?;
    if key == "config_version" || key.starts_with("config_version.") {
        return Err(SchemaError::ReservedKey(key.to_owned()));
    }
    if !keys.insert(key.to_owned()) {
        return Err(SchemaError::DuplicateKey(key.to_owned()));
    }
    Ok(())
}

/// The migrations must be exactly the steps 1->2, 2->3, ... up to `config_version`, each made of
/// operations that can be undone.
pub(super) fn check_migrations(current: u32, migrations: &[Migration]) -> Result<(), SchemaError> {
    let chain = |reason: String| SchemaError::MigrationChain { current, reason };
    if current == 0 {
        return Err(chain("config_version starts at 1".into()));
    }
    for m in migrations {
        let bad = |reason: &str| SchemaError::BadMigration {
            from: m.from,
            to: m.to,
            reason: reason.into(),
        };
        if m.from.checked_add(1) != Some(m.to) {
            return Err(bad("a migration goes from one version to the next"));
        }
        for op in &m.ops {
            match op {
                Op::Rename { from, to } => {
                    check_key(from)?;
                    check_key(to)?;
                    if from == to {
                        return Err(bad("a rename must change the key"));
                    }
                }
                Op::Drop { key, .. } => check_key(key)?,
                Op::MapValue { key, map } => {
                    check_key(key)?;
                    if map.is_empty() {
                        return Err(bad("a map_value needs a non-empty map"));
                    }
                    let outputs: BTreeSet<&String> = map.values().collect();
                    if outputs.len() != map.len() {
                        return Err(bad("a map_value must be one-to-one to be carried back"));
                    }
                }
            }
        }
    }
    let expected = usize::try_from(current - 1).unwrap_or(usize::MAX);
    if migrations.len() != expected {
        return Err(chain(format!(
            "{} steps declared, {expected} needed",
            migrations.len()
        )));
    }
    for (i, m) in migrations.iter().enumerate() {
        if usize::try_from(m.from).ok() != Some(i + 1) {
            return Err(chain(format!(
                "step {} should start at version {}",
                i + 1,
                i + 1
            )));
        }
    }
    Ok(())
}

pub(super) fn check_key(key: &str) -> Result<(), SchemaError> {
    let ok = !key.is_empty()
        && key.split('.').all(|seg| {
            !seg.is_empty()
                && seg
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        });
    if ok {
        Ok(())
    } else {
        Err(SchemaError::BadKey(key.to_owned()))
    }
}
