// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mutation pass 2026-12-17 (`docs/MUTATION.md`), feature `scan`: the scan job and the proposal header.
#![cfg(feature = "scan")]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use configurant::edit::Session;
use configurant::{Config, Loader, Schema};
use configurant_gui::{App, Effect, ScanJob, ScanSetup};
use configurant_scan::{Proposals, Resolver, ScanError, scan};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

const SCHEMA: &str = r#"
[project]
name = "demo"
version = "0.1.0"
summary = "a demo"
schema_version = 1

[[value]]
key = "server.port"
type = "int"
default = 8080
description = "listen port"
"#;

const SOURCE: &str = "fn main() {\n    let _ = std::env::var(\"APP_HOST\").unwrap_or(\"localhost\".into());\n    let name = String::from(\"X\");\n    let _ = std::env::var(name);\n}\n";

struct Std;

impl Resolver for Std {
    fn definition(
        &mut self,
        _file: &Path,
        _text: &str,
        _line: u32,
        _col: u32,
    ) -> Result<Option<String>, ScanError> {
        Ok(Some("/rust/library/std/src/env.rs".to_owned()))
    }
}

fn found() -> Proposals {
    let root = std::env::temp_dir().join(format!("cfg-gui-mut-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("src").join("main.rs"), SOURCE).unwrap();
    let schema = Schema::parse(SCHEMA).unwrap();
    let out = scan(&root, &schema, &mut Std).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    out
}

fn config() -> Config {
    let schema = Schema::parse(SCHEMA).unwrap();
    Loader::new(&schema).env(BTreeMap::new()).build().unwrap()
}

fn setup(schema_text: &str) -> ScanSetup {
    ScanSetup {
        schema_path: PathBuf::from("configurant.toml"),
        schema_text: schema_text.to_owned(),
        root: PathBuf::from("."),
        server: "no-such-language-server-xyzzy".to_owned(),
        wait: Duration::from_secs(1),
    }
}

struct Rig<'a> {
    app: App<'a>,
    job: Option<ScanJob>,
}

fn harness<'a>(config: &'a Config, schema_text: &str) -> Harness<'a, Rig<'a>> {
    let app = App::new(Session::new(config, None)).with_scan(setup(schema_text));
    Harness::new_ui_state(
        |ui, r: &mut Rig| {
            if let Effect::Scan(job) = r.app.ui(ui) {
                r.job = Some(job);
            }
        },
        Rig { app, job: None },
    )
}

fn job_of(schema_text: &str) -> ScanJob {
    let config = config();
    let mut h = harness(&config, schema_text);
    h.get_by_label("Add from scan").click();
    h.step();
    h.state_mut().job.take().expect("the button starts a scan")
}

#[test]
fn a_scan_job_names_its_root_and_server_but_never_the_schema_text() {
    let job = job_of(SCHEMA);
    let shown = format!("{job:?}");
    assert!(shown.contains("ScanJob") && shown.contains("no-such-language-server-xyzzy"));
    assert!(!shown.contains("schema_version") && !shown.contains("listen port"));
    // A server that is not there is an error, not an empty result.
    assert!(job.run().is_err());
}

#[test]
fn a_schema_that_does_not_parse_is_a_scan_error() {
    assert!(job_of("this is = not [a schema").run().is_err());
}

#[test]
fn the_header_names_computed_reads_and_has_no_conflict_line_without_a_conflict() {
    let config = config();
    let mut h = harness(&config, SCHEMA);
    h.get_by_label("Add from scan").click();
    h.step();
    h.state_mut().app.scanned(Ok(found()));
    h.run();
    assert!(
        h.query_by_label_contains("read(s) with a computed name are not proposed")
            .is_some()
    );
    assert!(h.query_by_label_contains("Decide by hand").is_none());
    assert!(h.query_by_label_contains("PARTIAL").is_none());
}

#[test]
fn the_scanning_screen_names_the_directory_being_scanned() {
    // Mutation pass 2026-12-17: `scanning_ui` survived returning at once without drawing anything.
    let config = config();
    let mut h = harness(&config, SCHEMA);
    h.get_by_label("Add from scan").click();
    h.step();
    h.step();
    assert!(h.query_by_label_contains("Scanning `.`").is_some());
    assert!(
        h.query_by_label_contains("Closing the window abandons the scan")
            .is_some()
    );
}
