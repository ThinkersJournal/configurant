// SPDX-License-Identifier: MIT OR Apache-2.0
//! Migrating a file from the TUI (ROADMAP row 56): nothing is written without the review's `y`, an outdated
//! file starts at that review, and no value of the file is drawn.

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
config_version = 2

[[value]]
key = "server.port"
type = "int"
default = 8080
description = "listen port"

[[value]]
key = "db.password"
type = "string"
secret = true
description = "database password"
env = "DEMO_DB_PASSWORD"

[[migration]]
from = 1
to = 2
ops = [{ op = "rename", from = "port", to = "server.port" }]
"#;

const OLD: &str = "config_version = 1\nport = 9000\n";
const CURRENT: &str = "config_version = 2\n[server]\nport = 9000\n";

fn press(app: &mut App, code: KeyCode) -> Effect {
    app.handle_key(KeyEvent::from(code))
}

fn screen(app: &App) -> String {
    let mut t = Terminal::new(TestBackend::new(80, 24)).unwrap();
    t.draw(|f| app.draw(f)).unwrap();
    t.backend().to_string()
}

fn with_app(loaded: &str, file: &str, test: impl FnOnce(App, &Schema)) {
    let schema = Schema::parse(SCHEMA).unwrap();
    let config = Loader::new(&schema)
        .file("app.toml", loaded)
        .env(BTreeMap::new())
        .build()
        .unwrap();
    let app = App::new(Session::new(&config, None)).with_file_text(file.to_owned());
    test(app, &schema);
}

#[test]
fn m_lists_the_migrations_and_writes_only_after_y() {
    with_app(CURRENT, CURRENT, |mut app, schema| {
        assert!(screen(&app).contains("m migrate"), "{}", screen(&app));
        press(&mut app, KeyCode::Char('m'));
        assert!(screen(&app).contains("carry the file back to config version 1"));
        assert!(matches!(press(&mut app, KeyCode::Enter), Effect::None));
        assert!(screen(&app).contains("renamed `server.port` to `port`"));
        assert!(matches!(press(&mut app, KeyCode::Char('x')), Effect::None));
        // `n` goes back to the list of migrations, `Esc` from there to the values.
        press(&mut app, KeyCode::Char('n'));
        assert!(screen(&app).contains("carry the file back"));
        press(&mut app, KeyCode::Esc);
        assert!(screen(&app).contains("server.port"));
        press(&mut app, KeyCode::Char('m'));
        press(&mut app, KeyCode::Enter);
        let Effect::Migrate(text) = press(&mut app, KeyCode::Char('y')) else {
            panic!("y must confirm");
        };
        assert_eq!(text, schema.migrate_back(CURRENT, 1).unwrap().text);
        app.migrated(Err("app.toml.bak exists".into()));
        assert!(screen(&app).contains("not written: app.toml.bak exists"));
        press(&mut app, KeyCode::Char('y'));
        app.migrated(Ok(()));
        assert!(screen(&app).contains("start configurant-tui again"));
        assert!(matches!(press(&mut app, KeyCode::Enter), Effect::Quit));
    });
}

#[test]
fn an_outdated_file_starts_at_the_review_and_n_leaves() {
    let schema = Schema::parse(SCHEMA).unwrap();
    let carried = schema.migrate(OLD, None).unwrap().text;
    with_app(&carried, OLD, |app, _| {
        let mut app = app.with_migration_due().unwrap();
        assert!(screen(&app).contains("renamed `port` to `server.port`"));
        assert!(!screen(&app).contains("9000"), "no value is drawn");
        assert!(matches!(press(&mut app, KeyCode::Char('n')), Effect::Quit));
    });
    with_app(&carried, OLD, |app, _| {
        let mut app = app.with_migration_due().unwrap();
        let Effect::Migrate(text) = press(&mut app, KeyCode::Char('y')) else {
            panic!("y must confirm");
        };
        assert_eq!(text, carried);
    });
}

#[test]
fn m_is_refused_with_staged_changes_and_says_when_there_is_nothing_to_do() {
    with_app(CURRENT, CURRENT, |mut app, _| {
        press(&mut app, KeyCode::Enter);
        press(&mut app, KeyCode::Char('1'));
        press(&mut app, KeyCode::Enter);
        press(&mut app, KeyCode::Char('m'));
        assert!(
            screen(&app).contains("unstage your changes"),
            "{}",
            screen(&app)
        );
    });
    with_app("", "", |mut app, _| {
        assert!(!screen(&app).contains("m migrate"));
        press(&mut app, KeyCode::Char('m'));
        assert!(screen(&app).contains("nothing to migrate"));
    });
}

#[test]
fn loading_carries_an_outdated_file_and_mounts_its_fragment() {
    use configurant_tui::launch;
    let dir = std::env::temp_dir().join(format!("configurant-tui-migrate-{}", std::process::id()));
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
