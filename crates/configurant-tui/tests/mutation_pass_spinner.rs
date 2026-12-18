// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mutation pass 2026-12-18 (`docs/MUTATION.md`): the copy spinner turns one step per `tick` through four frames and starts again. The app
//! stays in the copying screen until the caller hands back the result, so the test holds it still.

use std::collections::BTreeMap;

use configurant::edit::Session;
use configurant::persistant::{Durability, PersistantModule};
use configurant::{Loader, Modules, Needs, Schema};
use configurant_tui::{App, Effect, TransferSetup};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent};

const SCHEMA: &str = r#"
[project]
name = "demo"
version = "0.1.0"
summary = "a demo"
schema_version = 1

[[value]]
key = "storage.backend"
type = "string"
default = "memory"
description = "where records are kept"
provider = "persistant"
restart = true
"#;

fn module() -> PersistantModule {
    PersistantModule::new().min_durability(Durability::Volatile)
}

fn setup(endpoints: &[(&str, &str)]) -> TransferSetup {
    TransferSetup {
        module: module(),
        needs: Needs::default(),
        endpoints: endpoints
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<BTreeMap<_, _>>(),
    }
}

/// An app editing a file whose backend is `fs`, with the module registered; `f` drives it.
fn with_app<R>(
    transfer: Option<TransferSetup>,
    module: PersistantModule,
    f: impl FnOnce(&mut App) -> R,
) -> R {
    let schema = Schema::parse(SCHEMA).unwrap();
    let mut modules = Modules::new();
    modules.register(Box::new(module)).unwrap();
    let config = Loader::new(&schema)
        .modules(&modules)
        .file("demo.toml", "[storage]\nbackend = \"fs\"\n")
        .build()
        .unwrap();
    let mut app = App::new(Session::new(&config, Some(&modules)));
    if let Some(t) = transfer {
        app = app.with_transfer(t);
    }
    f(&mut app)
}

fn press(app: &mut App, code: KeyCode) -> Effect {
    app.handle_key(KeyEvent::from(code))
}

fn type_text(app: &mut App, text: &str) {
    for c in text.chars() {
        press(app, KeyCode::Char(c));
    }
}

/// The screen as words, so a phrase that wrapped still matches.
fn screen(app: &App) -> String {
    let mut t = Terminal::new(TestBackend::new(80, 24)).unwrap();
    t.draw(|f| app.draw(f)).unwrap();
    t.backend()
        .to_string()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Stage `fs` -> `memory`, review, confirm: the app should now be asking for endpoints.
fn confirm_the_switch(app: &mut App) -> Effect {
    press(app, KeyCode::Enter);
    type_text(app, "memory");
    press(app, KeyCode::Enter);
    press(app, KeyCode::Char('r'));
    press(app, KeyCode::Char('y'))
}

fn spinner(app: &App) -> String {
    let s = screen(app);
    let at = s.find("-> `memory` ").expect("the copying line is shown");
    s[at + "-> `memory` ".len()..]
        .chars()
        .next()
        .expect("a frame follows")
        .to_string()
}

#[test]
fn the_copy_spinner_turns_one_frame_per_tick_through_four_and_around() {
    with_app(Some(setup(&[])), module(), |app| {
        confirm_the_switch(app);
        type_text(app, "/some/dir");
        press(app, KeyCode::Enter);
        let started = press(app, KeyCode::Enter);
        assert!(
            !matches!(started, Effect::None),
            "the copy was handed to the caller"
        );
        let mut seen = vec![spinner(app)];
        for _ in 0..4 {
            app.tick();
            seen.push(spinner(app));
        }
        assert_eq!(seen, ["|", "/", "-", "\\", "|"]);
    });
}
