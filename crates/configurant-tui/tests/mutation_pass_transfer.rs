// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mutation pass 2026-12-17 (`docs/MUTATION.md`): the endpoint prompt's keys and its text.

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

#[test]
fn each_endpoint_says_what_it_takes_and_the_active_line_is_marked() {
    with_app(Some(setup(&[])), module(), |app| {
        confirm_the_switch(app);
        let s = screen(app);
        // The file backend opens from a path, the memory backend takes nothing.
        assert!(s.contains("(a directory or file path)"), "{s}");
        assert!(s.contains("(nothing: leave it empty)"), "{s}");
        assert!(s.contains("> source endpoint of `fs`: _"), "{s}");
        assert!(!s.contains("> target endpoint"), "{s}");
        press(app, KeyCode::Tab);
        let s = screen(app);
        assert!(s.contains("> target endpoint of `memory`: _"), "{s}");
        assert!(!s.contains("> source endpoint"), "{s}");
        press(app, KeyCode::Tab);
        assert!(screen(app).contains("> source endpoint of `fs`: _"));
    });
}

#[test]
fn typing_backspace_and_enter_edit_the_active_answer_and_move_on() {
    with_app(Some(setup(&[])), module(), |app| {
        confirm_the_switch(app);
        type_text(app, "abc");
        assert!(screen(app).contains("`fs`: abc_"), "{}", screen(app));
        press(app, KeyCode::Backspace);
        let s = screen(app);
        assert!(s.contains("`fs`: ab_") && !s.contains("abc"), "{s}");
        // Enter on the first line moves to the second, it does not start the copy.
        assert!(matches!(press(app, KeyCode::Enter), Effect::None));
        assert!(screen(app).contains("> target endpoint of `memory`: _"));
        type_text(app, "x");
        assert!(screen(app).contains("`memory`: x_"));
        press(app, KeyCode::Backspace);
        assert!(screen(app).contains("`memory`: _"));
    });
}

#[test]
fn escape_cancels_the_transfer_and_says_nothing_was_copied_or_written() {
    with_app(Some(setup(&[])), module(), |app| {
        confirm_the_switch(app);
        assert!(matches!(press(app, KeyCode::Esc), Effect::None));
        let s = screen(app);
        assert!(
            s.contains("transfer cancelled: nothing was copied or written"),
            "{s}"
        );
        assert!(!s.contains("Move the data"), "{s}");
    });
}

#[test]
fn the_review_lists_the_restart_and_says_whether_a_transfer_runs_first() {
    for (transfer, expected) in [
        (
            Some(setup(&[])),
            "Plan (a data transfer runs first, then the file is written):",
        ),
        (None, "Plan (shown, not run by this front end):"),
    ] {
        with_app(transfer, module(), |app| {
            press(app, KeyCode::Enter);
            type_text(app, "memory");
            press(app, KeyCode::Enter);
            press(app, KeyCode::Char('r'));
            let s = screen(app);
            assert!(s.contains("Restart needed for: storage.backend"), "{s}");
            assert!(s.contains(expected), "{s}");
        });
    }
}
