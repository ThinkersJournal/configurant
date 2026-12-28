// SPDX-License-Identifier: MIT OR Apache-2.0
//! The migrations a front end can offer for a file (ROADMAP row 56): the same ones `configurant migrate`
//! runs (up, `--from`, `--to`, `--mount-to`), and none that would fail.

use configurant::{MigrateError, MigrationChoice as C, Mount, Schema};

const SCHEMA: &str = r#"
[project]
name = "app"
version = "0.1.0"
summary = "an app"
schema_version = 1
config_version = 3

[[value]]
key = "title"
type = "string"
default = "demo"
description = "app name"

[[value]]
key = "db.password"
type = "string"
secret = true
env = "DEMO_DB_PASSWORD"
description = "database password"

[[migration]]
from = 1
to = 2
ops = [{ op = "rename", from = "name", to = "label" }]

[[migration]]
from = 2
to = 3
ops = [{ op = "rename", from = "label", to = "title" }]
"#;

const FRAGMENT: &str = r#"
[fragment]
name = "web"
version = "2.0.0"
summary = "web options"
schema_version = 1
config_version = 2

[[value]]
key = "listen.port"
type = "int"
default = 8080
description = "listen port"

[[migration]]
from = 1
to = 2
ops = [{ op = "rename", from = "port", to = "listen.port" }]
"#;

fn schema() -> Schema {
    Schema::parse_with(SCHEMA, &[Mount::new("web", FRAGMENT)]).expect("mounts")
}

fn choices(text: &str) -> Vec<C> {
    schema().migration_choices(text).expect("choices")
}

fn mount_to(to: u32) -> C {
    C::MountBack {
        mount: "web".into(),
        to,
    }
}

#[test]
fn an_older_file_is_offered_up_first_then_the_ways_back() {
    let text = "config_version = 2\nlabel = \"x\"\n\n[web]\nconfig_version = 2\n";
    assert_eq!(choices(text), [C::Up, C::Back(1), mount_to(1)]);
}

#[test]
fn an_older_mount_alone_is_enough_for_up() {
    let text = "config_version = 3\n\n[web]\nport = 9000\n";
    assert_eq!(choices(text), [C::Up, C::Back(2), C::Back(1)]);
}

#[test]
fn a_current_file_is_offered_only_the_ways_back() {
    let text = "config_version = 3\ntitle = \"x\"\n\n[web]\nconfig_version = 2\n";
    assert_eq!(choices(text), [C::Back(2), C::Back(1), mount_to(1)]);
}

#[test]
fn a_file_with_no_version_is_offered_each_version_it_could_be() {
    assert_eq!(choices("name = \"x\"\n"), [C::UpFrom(1), C::UpFrom(2)]);
    assert_eq!(choices(""), []);
    assert_eq!(choices("# only a comment\n"), []);
}

#[test]
fn a_newer_or_broken_file_is_an_error() {
    let s = schema();
    assert!(matches!(
        s.migration_choices("config_version = 9\n"),
        Err(MigrateError::Newer {
            found: 9,
            current: 3
        })
    ));
    assert!(matches!(
        s.migration_choices("config_version = 3\n[web]\nconfig_version = 7\n"),
        Err(MigrateError::MountNewer { found: 7, .. })
    ));
    assert!(matches!(
        s.migration_choices("config_version = \n"),
        Err(MigrateError::FileParse { .. })
    ));
}

#[test]
fn every_offered_choice_runs() {
    let s = schema();
    for text in [
        "config_version = 2\nlabel = \"x\"\n\n[web]\nconfig_version = 2\n",
        "config_version = 3\n\n[web]\nport = 9000\n",
        "name = \"x\"\n",
    ] {
        for c in choices(text) {
            let m = s.migrate_choice(text, &c);
            assert!(m.is_ok(), "{c:?} on {text:?}: {m:?}");
        }
    }
}

#[test]
fn a_choice_does_what_its_command_line_form_does_and_says_so() {
    let s = schema();
    let old = "config_version = 1\nname = \"x\"\n";
    let up = s.migrate_choice(old, &C::Up).expect("up");
    assert_eq!(up.text, s.migrate(old, None).expect("cli").text);
    assert_eq!(
        C::Up.to_string(),
        "carry the file up to the current version"
    );
    assert_eq!(
        C::UpFrom(2).to_string(),
        "carry the file up, reading it as config version 2"
    );
    assert_eq!(
        C::Back(1).to_string(),
        "carry the file back to config version 1"
    );
    assert_eq!(
        mount_to(1).to_string(),
        "carry `web` back to config version 1"
    );
}
