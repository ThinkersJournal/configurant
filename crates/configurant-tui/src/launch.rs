// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the `configurant-tui` binary does before the screen is taken over and after a confirmed change, kept here so
//! tests can reach it: the `--endpoint` answers, the PersistAnt module built from the flags, and the write with its
//! `.bak`. [`crate::App`] itself still never writes a file; the binary calls these.

use std::collections::BTreeMap;
use std::path::Path;

use configurant::edit::Confirmed;
use configurant::persistant::{Durability, PersistantModule, parse_endpoint};
use configurant::{Config, Loader, MigrationChoice, Modules, Mount, Needs, Schema};

/// Write the confirmed file text, saving `<file>.bak` first when the file exists (refused if the backup does).
pub fn write(file: &Path, existing: &str, confirmed: &Confirmed) -> Result<(), String> {
    let text = confirmed.file_text(existing).map_err(|e| e.to_string())?;
    configurant::edit::save_with_backup(file, existing, &text)
}

/// The `--endpoint` answers, checked now so a mistake is reported before the screen is taken over. The
/// answer is never echoed: it may be a URL someone typed by mistake.
pub fn endpoint_answers(
    module: &PersistantModule,
    given: &[String],
) -> Result<BTreeMap<String, String>, String> {
    let mut out = BTreeMap::new();
    for item in given {
        let Some((id, answer)) = item.split_once('=') else {
            return Err("--endpoint wants ID=ANSWER".to_owned());
        };
        let Some(spec) = module.endpoint_spec(id) else {
            return Err(format!(
                "--endpoint: backend `{id}` is not offered by this build"
            ));
        };
        if let Err(e) = parse_endpoint(answer, &spec) {
            return Err(format!("--endpoint for `{id}`: {e}"));
        }
        out.insert(id.to_owned(), answer.to_owned());
    }
    Ok(out)
}

/// The PersistAnt module the flags describe: at least `min_durability`, and `needs` only when it asks for something.
pub fn persistant_module(min_durability: Durability, needs: &Needs) -> PersistantModule {
    let mut module = PersistantModule::new().min_durability(min_durability);
    if !needs.required.is_empty() || !needs.order.is_empty() {
        module = module.needs(needs.clone());
    }
    module
}

/// The schema with each `NAME=FILE` fragment mounted under NAME.
pub fn schema(text: &str, mounts: &[String]) -> Result<Schema, String> {
    let mut parsed = Vec::new();
    for m in mounts {
        let (name, file) = m
            .split_once('=')
            .filter(|(n, f)| !n.is_empty() && !f.is_empty())
            .ok_or_else(|| format!("--mount `{m}` must be NAME=FILE"))?;
        let fragment =
            std::fs::read_to_string(file).map_err(|e| format!("cannot read {file}: {e}"))?;
        parsed.push(Mount::new(name, &fragment));
    }
    Schema::parse_with(text, &parsed).map_err(|e| e.to_string())
}

/// Load the file. One that is older than the schema loads as it would be once migrated, and the flag says
/// so: the front end then starts at that migration's review.
pub fn load(
    schema: &Schema,
    modules: &Modules,
    name: &str,
    existing: &str,
    env: &BTreeMap<String, String>,
) -> Result<(Config, bool), String> {
    let build = |text: &str| {
        Loader::new(schema)
            .modules(modules)
            .file(name, text)
            .env(env.clone())
            .build()
    };
    let error = match build(existing) {
        Ok(c) => return Ok((c, false)),
        Err(e) => e.to_string(),
    };
    let due = schema
        .migration_choices(existing)
        .is_ok_and(|c| c.first() == Some(&MigrationChoice::Up));
    if !due {
        return Err(error);
    }
    let carried = schema
        .migrate_choice(existing, &MigrationChoice::Up)
        .map_err(|e| format!("{name}: {e}"))?;
    let config = build(&carried.text).map_err(|e| e.to_string())?;
    Ok((config, true))
}
