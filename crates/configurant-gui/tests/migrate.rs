// SPDX-License-Identifier: MIT OR Apache-2.0
//! Migrating a file from the window (ROADMAP row 56): nothing is written without "Write the file", an
//! outdated file starts at that review, and no value of the file is drawn.

use std::collections::BTreeMap;

use configurant::edit::Session;
use configurant::{Config, Loader, Schema};
use configurant_gui::{App, Effect};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

const SCHEMA: &str = r#"
[project]
name = "demo"
version = "0.1.0"
summary = "a demo"
schema_version = 1
config_version = 2

[[value]]
key = "server.port"
type = "int"
default = 8080
description = "listen port"

[[migration]]
from = 1
to = 2
ops = [{ op = "rename", from = "port", to = "server.port" }]
"#;

const OLD: &str = "config_version = 1\nport = 9000\n";
const CURRENT: &str = "config_version = 2\n[server]\nport = 9000\n";

struct State<'a> {
    app: App<'a>,
    written: Option<String>,
    quit: bool,
}

fn config(loaded: &str) -> Config {
    let schema = Schema::parse(SCHEMA).unwrap();
    Loader::new(&schema)
        .file("app.toml", loaded)
        .env(BTreeMap::new())
        .build()
        .unwrap()
}

fn harness(app: App<'_>) -> Harness<'_, State<'_>> {
    let state = State {
        app,
        written: None,
        quit: false,
    };
    Harness::new_ui_state(
        |ui, s: &mut State| match s.app.ui(ui) {
            Effect::Quit => s.quit = true,
            Effect::Migrate(text) => s.written = Some(text),
            _ => {}
        },
        state,
    )
}

fn click(h: &mut Harness<'_, State<'_>>, label: &str) {
    h.get_by_label(label).click();
    h.run();
}

const BACK: &str = "carry the file back to config version 1";

#[test]
fn migrate_lists_the_choices_and_writes_only_after_the_review() {
    let config = config(CURRENT);
    let app = App::new(Session::new(&config, None)).with_file_text(CURRENT.to_owned());
    let mut h = harness(app);
    click(&mut h, "Migrate");
    click(&mut h, BACK);
    assert!(h.state().written.is_none());
    assert!(
        h.query_by_label_contains("renamed `server.port` to `port`")
            .is_some()
    );
    click(&mut h, "Go back");
    click(&mut h, "Cancel");
    assert!(h.query_by_label("Values").is_some());
    click(&mut h, "Migrate");
    click(&mut h, BACK);
    click(&mut h, "Write the file");
    let expected = Schema::parse(SCHEMA)
        .unwrap()
        .migrate_back(CURRENT, 1)
        .unwrap();
    assert_eq!(h.state().written.as_deref(), Some(expected.text.as_str()));
    h.state_mut()
        .app
        .migrated(Err("app.toml.bak exists".into()));
    h.run();
    assert!(
        h.query_by_label_contains("not written: app.toml.bak exists")
            .is_some()
    );
    click(&mut h, "Write the file");
    h.state_mut().app.migrated(Ok(()));
    h.run();
    assert!(
        h.query_by_label_contains("start configurant-gui again")
            .is_some()
    );
}

#[test]
fn an_outdated_file_starts_at_the_review_and_quit_leaves() {
    let carried = Schema::parse(SCHEMA)
        .unwrap()
        .migrate(OLD, None)
        .unwrap()
        .text;
    let config = config(&carried);
    let app = App::new(Session::new(&config, None))
        .with_file_text(OLD.to_owned())
        .with_migration_due()
        .unwrap();
    let mut h = harness(app);
    h.run();
    assert!(
        h.query_by_label_contains("renamed `port` to `server.port`")
            .is_some()
    );
    assert!(
        h.query_by_label_contains("9000").is_none(),
        "no value is drawn"
    );
    click(&mut h, "Quit");
    assert!(h.state().quit && h.state().written.is_none());
}

#[test]
fn there_is_no_migrate_button_for_an_empty_file() {
    let config = config("");
    let app = App::new(Session::new(&config, None)).with_file_text(String::new());
    let mut h = harness(app);
    h.run();
    assert!(h.query_by_label("Migrate").is_none());
}

#[test]
fn loading_carries_an_outdated_file_and_mounts_its_fragment() {
    use configurant_gui::launch;
    let dir = std::env::temp_dir().join(format!("configurant-gui-migrate-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let fragment = dir.join("web.toml");
    std::fs::write(
        &fragment,
        "[fragment]\nname = \"web\"\nversion = \"1.0.0\"\nsummary = \"web\"\nschema_version = 1\n\n[[value]]\nkey = \"size\"\ntype = \"int\"\ndefault = 1\ndescription = \"size\"\n",
    )
    .unwrap();
    let mounts = [format!("web={}", fragment.display())];
    let schema = launch::schema(SCHEMA, &mounts).unwrap();
    assert!(schema.get("web.size").is_some());
    assert!(
        launch::schema(SCHEMA, &["web".to_owned()])
            .unwrap_err()
            .contains("NAME=FILE")
    );
    std::fs::remove_dir_all(&dir).unwrap();

    let modules = configurant::Modules::new();
    let load = |text: &str| launch::load(&schema, &modules, "app.toml", text, &BTreeMap::new());
    let (config, due) = load(OLD).unwrap();
    assert!(due);
    assert_eq!(config.explain("server.port").unwrap().chain.len(), 2);
    assert!(!load(CURRENT).unwrap().1);
    // Anything else wrong is still the load's own error, not a migration.
    assert!(
        load("config_version = 2\nsevrer = 1\n")
            .unwrap_err()
            .contains("sevrer")
    );
    assert!(
        load("config_version = 9\n")
            .unwrap_err()
            .contains("version 9")
    );
}

#[test]
fn migrate_is_refused_while_changes_are_staged() {
    let config = config(CURRENT);
    let app = App::new(Session::new(&config, None)).with_file_text(CURRENT.to_owned());
    let mut h = harness(app);
    click(&mut h, "Edit");
    h.get_by_label("New value").type_text("1");
    h.run();
    click(&mut h, "Stage");
    click(&mut h, "Migrate");
    assert!(h.query_by_label_contains("unstage your changes").is_some());
    assert!(h.query_by_label(BACK).is_none());
}
