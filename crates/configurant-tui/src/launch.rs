// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the `configurant-tui` binary does before the screen is taken over and after a confirmed change, kept here so
//! tests can reach it: the `--endpoint` answers, the PersistAnt module built from the flags, and the write with its
//! `.bak`. [`crate::App`] itself still never writes a file; the binary calls these.

use std::collections::BTreeMap;
use std::path::Path;

use configurant::Needs;
use configurant::edit::Confirmed;
use configurant::persistant::{Durability, PersistantModule, parse_endpoint};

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
