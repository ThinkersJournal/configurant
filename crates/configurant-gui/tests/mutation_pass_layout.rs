// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mutation pass 2026-12-18 (`docs/MUTATION.md`): the value list and the scan pick list scroll inside a height of their own, so the buttons
//! under them stay on a small window however many rows there are.
#![cfg(feature = "scan")]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use configurant::edit::Session;
use configurant::{Config, Loader, Schema};
use configurant_gui::{App, Effect, ScanSetup};
use configurant_scan::{Resolver, ScanError, scan};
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

/// Answers every definition request with `std::env`, or with nothing at all.
struct Scripted(bool);

impl Resolver for Scripted {
    fn definition(
        &mut self,
        _file: &Path,
        _text: &str,
        _line: u32,
        _col: u32,
    ) -> Result<Option<String>, ScanError> {
        Ok(self.0.then(|| "/rust/library/std/src/env.rs".to_owned()))
    }
}

fn config() -> Config {
    let schema = Schema::parse(SCHEMA).unwrap();
    Loader::new(&schema).env(BTreeMap::new()).build().unwrap()
}

#[derive(Default)]
struct State {
    scan_started: bool,
}

fn setup() -> ScanSetup {
    ScanSetup {
        schema_path: PathBuf::from("configurant.toml"),
        schema_text: SCHEMA.to_owned(),
        root: PathBuf::from("."),
        server: "unused".to_owned(),
        wait: Duration::from_secs(1),
    }
}

/// The app rides in the harness state beside what the caller would have been handed.
struct Rig<'a> {
    app: App<'a>,
    seen: State,
}

const WINDOW_HEIGHT: f32 = 380.0;

fn many_values() -> String {
    let mut s = String::from(
        "[project]\nname = \"demo\"\nversion = \"0.1.0\"\nsummary = \"a demo\"\nschema_version = 1\n",
    );
    for i in 0..40 {
        s.push_str(&format!(
            "\n[[value]]\nkey = \"group.item{i}\"\ntype = \"int\"\ndefault = {i}\ndescription = \"item {i}\"\n"
        ));
    }
    s
}

fn small_harness<'a>(config: &'a Config, setup_text: &str) -> Harness<'a, Rig<'a>> {
    let mut s = setup();
    s.schema_text = setup_text.to_owned();
    let app = App::new(Session::new(config, None)).with_scan(s);
    Harness::builder()
        .with_size([520.0, WINDOW_HEIGHT])
        .build_ui_state(
            |ui, r: &mut Rig| {
                if let Effect::Scan(_) = r.app.ui(ui) {
                    r.seen.scan_started = true;
                }
            },
            Rig {
                app,
                seen: State::default(),
            },
        )
}

#[test]
fn forty_values_scroll_and_the_buttons_under_the_list_stay_in_the_window() {
    let text = many_values();
    let schema = Schema::parse(&text).unwrap();
    let config = Loader::new(&schema).env(BTreeMap::new()).build().unwrap();
    let mut h = small_harness(&config, &text);
    h.run();
    let quit = h.get_by_label("Quit").rect();
    assert!(
        quit.max.y <= WINDOW_HEIGHT,
        "the list scrolls, so Quit stays on screen"
    );
    let shown = h
        .query_all_by_label_contains("group.item")
        .filter(|n| n.rect().max.y <= quit.min.y)
        .count();
    assert!(shown >= 8, "the list uses the room it has");
}

#[test]
fn forty_proposed_entries_scroll_and_the_buttons_under_them_stay_in_the_window() {
    let mut source = String::from("fn main() {\n");
    for i in 0..40 {
        source.push_str(&format!("    let _ = std::env::var(\"APP_VAR_{i}\");\n"));
    }
    source.push_str("}\n");
    let root = std::env::temp_dir().join(format!("cfg-gui-layout-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("src").join("main.rs"), source).unwrap();
    let schema = Schema::parse(SCHEMA).unwrap();
    let found = scan(&root, &schema, &mut Scripted(true)).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    let config = config();
    let mut h = small_harness(&config, SCHEMA);
    h.get_by_label("Add from scan").click();
    h.step();
    h.state_mut().app.scanned(Ok(found));
    h.run();
    let cancel = h.get_by_label("Cancel").rect();
    assert!(
        cancel.max.y <= WINDOW_HEIGHT,
        "the proposals scroll, so Cancel stays on screen"
    );
    let shown = h
        .query_all_by_label_contains("APP_VAR_")
        .filter(|n| n.rect().max.y <= cancel.min.y)
        .count();
    assert!(shown >= 7, "the proposals use the room they have");
}
