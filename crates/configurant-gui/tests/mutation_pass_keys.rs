// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mutation pass 2026-12-17, next pass on the window (`docs/MUTATION.md`): the quit chord, leaving the edit box, the detail pane.

use std::collections::BTreeMap;

use configurant::edit::{Confirmed, Session};
use configurant::{Config, Loader, Schema};
use configurant_gui::{App, Effect};
use eframe::egui::{Key, Modifiers};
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
min = 1
max = 65535
description = "listen port"

[[value]]
key = "db.password"
type = "string"
secret = true
description = "database password"
env = "DEMO_DB_PASSWORD"

[[value]]
key = "log.level"
type = "enum"
choices = ["info", "debug"]
default = "info"
description = "log level"
"#;

const SECRET: &str = "hunter2-secret";

fn config() -> Config {
    let schema = Schema::parse(SCHEMA).unwrap();
    Loader::new(&schema)
        .env(BTreeMap::from([("DEMO_DB_PASSWORD".into(), SECRET.into())]))
        .build()
        .unwrap()
}

struct State<'a> {
    app: App<'a>,
    written: Option<Confirmed>,
    quit: bool,
}

fn harness(config: &Config) -> Harness<'_, State<'_>> {
    let state = State {
        app: App::new(Session::new(config, None)),
        written: None,
        quit: false,
    };
    Harness::new_ui_state(
        |ui, s: &mut State| match s.app.ui(ui) {
            Effect::None => {}
            Effect::Quit => s.quit = true,
            Effect::Write(c) => s.written = Some(c),
            _ => {}
        },
        state,
    )
}

#[test]
fn the_command_chord_quits_and_a_plain_q_does_not() {
    let config = config();
    let mut h = harness(&config);
    h.key_press(Key::Q);
    h.run();
    assert!(!h.state().quit, "a plain Q is not the quit chord");
    h.key_press_modifiers(Modifiers::COMMAND, Key::Q);
    h.run();
    assert!(h.state().quit, "Command-Q quits");
}

#[test]
fn leaving_the_edit_box_without_enter_does_not_stage() {
    let config = config();
    let mut h = harness(&config);
    h.get_by_label("Edit").click();
    h.run();
    h.get_by_label("New value").type_text("9002");
    h.run();
    h.key_press(Key::Tab);
    h.run();
    assert!(h.query_by_label("Stage").is_some(), "still in the editor");
    assert!(h.query_by_label_contains("8080 -> 9002").is_none());
    h.get_by_label("New value").focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert!(
        h.query_by_label_contains("8080 -> 9002").is_some(),
        "Enter in the box stages"
    );
}

#[test]
fn the_detail_pane_lists_choices_only_for_a_value_that_has_them() {
    let config = config();
    let mut h = harness(&config);
    assert!(
        h.query_by_label_contains("Choices:").is_none(),
        "an integer has no choices"
    );
    h.get_by_label_contains("log.level").click();
    h.run();
    assert!(h.query_by_label_contains("Choices: info, debug").is_some());
}
