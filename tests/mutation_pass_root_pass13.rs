// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mutation pass 2026-12-21 (`docs/MUTATION.md`, PR 13): the level alias `information`, the line break between
//! the errors of one load, the call count of a directory check, and a schema value added without choices.

use configurant::keycheck::check_dir;
use configurant::{ConfigError, Errors, Origin, Schema, ValueType};

#[cfg(feature = "logging")]
#[test]
fn the_word_information_suggests_the_info_level() {
    use std::collections::BTreeMap;

    use configurant::modules::logging::Logging;
    use configurant::{Loader, Modules};

    let schema = Schema::parse(
        "[project]\nname = \"demo\"\nversion = \"0.1.0\"\nsummary = \"\"\nschema_version = 1\n\n\
         [[value]]\nkey = \"log\"\ntype = \"string\"\ndefault = \"info\"\ndescription = \"what to log\"\n\
         env = \"LOG\"\nprovider = \"logging\"\n",
    )
    .unwrap();
    let mut modules = Modules::new();
    modules.register(Box::new(Logging::new())).unwrap();
    let env = BTreeMap::from([("LOG".to_owned(), "information".to_owned())]);
    let errors = Loader::new(&schema)
        .modules(&modules)
        .env(env)
        .build()
        .expect_err("refused");
    let text = errors.to_string();
    assert!(text.contains("did you mean `info`"), "{text}");
}

fn unknown(key: &str) -> ConfigError {
    ConfigError::UnknownKey {
        key: key.to_owned(),
        suggestion: None,
        origin: Origin::Default,
    }
}

#[test]
fn the_errors_of_one_load_are_one_per_line() {
    let text = Errors(vec![unknown("a.one"), unknown("b.two"), unknown("c.three")]).to_string();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 3, "{text}");
    assert!(
        lines[0].contains("a.one") && lines[1].contains("b.two") && lines[2].contains("c.three")
    );
    assert!(!text.ends_with('\n'), "no trailing break");
    assert_eq!(Errors(vec![unknown("only")]).to_string().lines().count(), 1);
}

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

#[test]
fn a_directory_check_adds_up_the_calls_of_every_file() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(
        root.path().join("a.rs"),
        "fn f(c: &C) {\n    let _ = c.get::<u16>(\"server.port\");\n    let _ = c.get::<u16>(\"server.port\");\n    let _ = c.get::<u16>(name);\n}\n",
    )
    .unwrap();
    std::fs::create_dir(root.path().join("sub")).unwrap();
    std::fs::write(
        root.path().join("sub").join("b.rs"),
        "fn g(c: &C) {\n    let _ = c.get::<u16>(\"server.port\");\n    let _ = c.get::<u16>(name);\n    let _ = c.get::<u16>(other);\n}\n",
    )
    .unwrap();
    let schema = Schema::parse(SCHEMA).unwrap();
    let r = check_dir(&schema, root.path()).unwrap();
    assert_eq!(r.checked, 3, "{r:?}");
    assert_eq!(r.dynamic, 3, "{r:?}");
    assert!(r.unknown.is_empty(), "{r:?}");
}

#[test]
fn a_value_added_without_choices_has_no_choices_line_and_one_with_choices_has_them() {
    use configurant::schema_edit::{NewValue, add_value};

    let base = "[project]\nname = \"t\"\nversion = \"1.0.0\"\nschema_version = 1\n";
    let plain = NewValue::new("a.name", ValueType::String, "a name");
    let out = add_value(base, &plain).unwrap();
    assert!(!out.contains("choices"), "{out}");

    let mut pick = NewValue::new("a.mode", ValueType::Enum, "a mode");
    pick.choices = vec!["fast".to_owned(), "slow".to_owned()];
    let out = add_value(base, &pick).unwrap();
    assert!(out.contains("choices = [\"fast\", \"slow\"]"), "{out}");
    let s = Schema::parse(&out).unwrap();
    assert!(s.get("a.mode").is_some());
}
