// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mutation pass 2026-12-17 (`docs/MUTATION.md`): the key arms and hint text that no test pressed or read.

use std::collections::BTreeMap;

use configurant::edit::Session;
use configurant::{Loader, Schema};
use configurant_tui::{App, Effect};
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
key = "server.port"
type = "int"
default = 8080
min = 1
max = 65535
description = "listen port"

[[value]]
key = "server.host"
type = "string"
default = "localhost"
description = "listen host"
"#;

fn press(app: &mut App, code: KeyCode) -> Effect {
    app.handle_key(KeyEvent::from(code))
}

fn screen(app: &App) -> String {
    let mut t = Terminal::new(TestBackend::new(120, 24)).unwrap();
    t.draw(|f| app.draw(f)).unwrap();
    t.backend().to_string()
}

fn config() -> configurant::Config {
    let schema = Schema::parse(SCHEMA).unwrap();
    Loader::new(&schema).env(BTreeMap::new()).build().unwrap()
}

#[test]
fn up_and_k_move_the_selection_up_and_stop_at_the_top() {
    let config = config();
    let mut app = App::new(Session::new(&config, None));
    let first = screen(&app);
    press(&mut app, KeyCode::Down);
    assert_ne!(screen(&app), first, "Down moved the selection");
    press(&mut app, KeyCode::Up);
    assert_eq!(screen(&app), first, "Up came back");
    press(&mut app, KeyCode::Char('j'));
    press(&mut app, KeyCode::Char('k'));
    assert_eq!(screen(&app), first, "k came back");
    press(&mut app, KeyCode::Up);
    assert_eq!(screen(&app), first, "Up at the top stays");
}

#[test]
fn u_unstages_the_selected_value_and_q_or_escape_quit() {
    let config = config();
    let mut app = App::new(Session::new(&config, None));
    press(&mut app, KeyCode::Enter);
    for c in "9001".chars() {
        press(&mut app, KeyCode::Char(c));
    }
    press(&mut app, KeyCode::Enter);
    assert!(screen(&app).contains("8080 -> 9001"));
    press(&mut app, KeyCode::Char('u'));
    assert!(!screen(&app).contains("8080 -> 9001"), "u unstaged it");
    press(&mut app, KeyCode::Char('r'));
    assert!(screen(&app).contains("nothing to review"));
    assert!(matches!(press(&mut app, KeyCode::Esc), Effect::Quit));
    assert!(matches!(press(&mut app, KeyCode::Char('q')), Effect::Quit));
}

#[test]
fn backspace_removes_the_last_typed_character_and_the_edit_hint_shows() {
    let config = config();
    let mut app = App::new(Session::new(&config, None));
    press(&mut app, KeyCode::Enter);
    let s = screen(&app);
    assert!(
        s.contains("Enter stage   Tab next choice   Esc cancel"),
        "{s}"
    );
    assert!(
        !s.contains("r review & confirm"),
        "the list hint is not shown while editing"
    );
    for c in "123".chars() {
        press(&mut app, KeyCode::Char(c));
    }
    press(&mut app, KeyCode::Backspace);
    assert!(screen(&app).contains("new value> 12"));
    assert!(!screen(&app).contains("new value> 123"));
}

#[test]
fn the_list_hint_names_its_keys_and_no_scan_key_without_a_scan() {
    let config = config();
    let app = App::new(Session::new(&config, None));
    let s = screen(&app);
    assert!(
        s.contains("Up/Down select   Enter edit   u unstage   r review & confirm   q quit"),
        "{s}"
    );
    assert!(!s.contains("a add from scan"));
}

#[test]
fn escape_or_n_in_the_review_goes_back_without_a_write() {
    let config = config();
    let mut app = App::new(Session::new(&config, None));
    press(&mut app, KeyCode::Enter);
    for c in "9001".chars() {
        press(&mut app, KeyCode::Char(c));
    }
    press(&mut app, KeyCode::Enter);
    for back in [KeyCode::Esc, KeyCode::Char('n')] {
        press(&mut app, KeyCode::Char('r'));
        assert!(screen(&app).contains("nothing is written until you confirm"));
        assert!(matches!(press(&mut app, back), Effect::None));
        assert!(
            !screen(&app).contains("nothing is written until you confirm"),
            "back to the list"
        );
        assert!(
            screen(&app).contains("8080 -> 9001"),
            "the edit is still staged"
        );
    }
}
