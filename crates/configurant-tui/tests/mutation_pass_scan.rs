// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mutation pass 2026-12-17 (`docs/MUTATION.md`), feature `scan`: the scan job and the proposal list.
#![cfg(feature = "scan")]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use configurant::edit::Session;
use configurant::{Loader, Schema};
use configurant_scan::{Resolver, ScanError, scan};
use configurant_tui::{App, Effect, ScanSetup};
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
description = "listen port"
"#;

const SOURCE: &str = "fn main() {\n    let _ = std::env::var(\"APP_HOST\").unwrap_or(\"localhost\".into());\n    let _ = std::env::var(\"APP_MODE\").unwrap_or(\"fast\".into());\n    let name = String::from(\"X\");\n    let _ = std::env::var(name);\n}\n";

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

fn found(name: &str) -> configurant_scan::Proposals {
    let root = std::env::temp_dir().join(format!("cfg-tui-mut-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("src").join("main.rs"), SOURCE).unwrap();
    let schema = Schema::parse(SCHEMA).unwrap();
    let out = scan(&root, &schema, &mut Std).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    out
}

fn press(app: &mut App, code: KeyCode) -> Effect {
    app.handle_key(KeyEvent::from(code))
}

fn screen(app: &App) -> String {
    let mut t = Terminal::new(TestBackend::new(140, 24)).unwrap();
    t.draw(|f| app.draw(f)).unwrap();
    t.backend().to_string()
}

fn config() -> configurant::Config {
    let schema = Schema::parse(SCHEMA).unwrap();
    Loader::new(&schema).env(BTreeMap::new()).build().unwrap()
}

fn with_scan<'a>(config: &'a configurant::Config, schema_text: &str) -> App<'a> {
    App::new(Session::new(config, None)).with_scan(ScanSetup {
        schema_path: PathBuf::from("configurant.toml"),
        schema_text: schema_text.to_owned(),
        root: PathBuf::from("."),
        server: "no-such-language-server-xyzzy".to_owned(),
        wait: Duration::from_secs(1),
    })
}

#[test]
fn a_scan_job_names_its_root_and_server_but_never_the_schema_text() {
    let config = config();
    let mut app = with_scan(&config, SCHEMA);
    let Effect::Scan(job) = press(&mut app, KeyCode::Char('a')) else {
        panic!("a starts a scan");
    };
    let shown = format!("{job:?}");
    assert!(shown.contains("ScanJob") && shown.contains("no-such-language-server-xyzzy"));
    assert!(!shown.contains("schema_version") && !shown.contains("listen port"));
    // A server that is not there is an error, not an empty result.
    assert!(job.run().is_err());
}

#[test]
fn a_schema_that_does_not_parse_is_a_scan_error() {
    let config = config();
    let mut app = with_scan(&config, "this is = not [a schema");
    let Effect::Scan(job) = press(&mut app, KeyCode::Char('a')) else {
        panic!("a starts a scan");
    };
    assert!(job.run().is_err());
}

#[test]
fn the_scan_hint_and_the_header_say_what_was_found_and_what_was_not_proposed() {
    let config = config();
    let mut app = with_scan(&config, SCHEMA);
    assert!(screen(&app).contains("a add from scan"));
    press(&mut app, KeyCode::Char('a'));
    app.scanned(Ok(found("header")));
    let s = screen(&app);
    assert!(s.contains("APP_HOST -> app.host"), "{s}");
    assert!(
        s.contains("read(s) with a computed name are not proposed"),
        "{s}"
    );
    assert!(
        !s.contains("Decide by hand"),
        "no conflict, no conflict line: {s}"
    );
    assert!(!s.contains("PARTIAL"), "{s}");
}

#[test]
fn the_proposal_list_moves_with_up_k_and_leaves_with_escape_or_q() {
    let config = config();
    let mut app = with_scan(&config, SCHEMA);
    press(&mut app, KeyCode::Char('a'));
    app.scanned(Ok(found("moves")));
    let top = screen(&app);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Char(' '));
    assert!(
        screen(&app).contains("[x] APP_MODE"),
        "the second line is ticked"
    );
    press(&mut app, KeyCode::Up);
    press(&mut app, KeyCode::Char(' '));
    assert!(
        screen(&app).contains("[x] APP_HOST"),
        "Up went to the first line"
    );
    press(&mut app, KeyCode::Char('j'));
    press(&mut app, KeyCode::Char('k'));
    press(&mut app, KeyCode::Char(' '));
    assert!(
        !screen(&app).contains("[x] APP_HOST"),
        "k went back to the first line and unticked it"
    );
    for leave in [KeyCode::Esc, KeyCode::Char('q')] {
        press(&mut app, KeyCode::Char('a'));
        app.scanned(Ok(found("again")));
        assert!(screen(&app).contains("proposed entries") || screen(&app).contains("APP_HOST"));
        press(&mut app, leave);
        assert!(
            !screen(&app).contains("APP_HOST -> app.host"),
            "left the list"
        );
    }
    let _ = top;
}

#[test]
fn the_scanning_screen_shows_a_spinner_that_turns_with_the_ticks() {
    // Mutation pass 2026-12-17: the Scanning screen was never drawn by a test.
    let config = config();
    let mut app = with_scan(&config, SCHEMA);
    press(&mut app, KeyCode::Char('a'));
    let at = |app: &App| screen(app);
    let first = at(&app);
    assert!(first.contains("Scanning"), "{first}");
    app.tick();
    let second = at(&app);
    assert_ne!(first, second, "one tick turns the spinner");
    for _ in 0..3 {
        app.tick();
    }
    assert_eq!(at(&app), first, "four ticks turn it all the way round");
}

#[test]
fn a_blank_line_separates_the_proposal_header_from_the_list() {
    // Mutation pass 2026-12-18: `tui` `lib.rs` 780:59 (`header.len() + 1` to `* 1`) took the spacer row away.
    let config = config();
    let mut app = with_scan(&config, SCHEMA);
    press(&mut app, KeyCode::Char('a'));
    app.scanned(Ok(found("spacer")));
    let s = screen(&app);
    let rows: Vec<&str> = s.lines().collect();
    let title = rows
        .iter()
        .position(|r| r.contains("proposed entries"))
        .expect("the list is drawn");
    assert!(title >= 2, "the header sits above the list");
    let above = rows[title - 1].trim_matches(|c: char| c == '"' || c == ' ');
    assert!(above.is_empty(), "the row above the list is blank");
    assert!(
        !rows[title - 2]
            .trim_matches(|c: char| c == '"' || c == ' ')
            .is_empty(),
        "and the header is the row before that"
    );
}
