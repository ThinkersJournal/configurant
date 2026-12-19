// SPDX-License-Identifier: MIT OR Apache-2.0
//! `Config::value` returns a `ConfigValue` that shows `<redacted>` under `Debug` and `Display` for a secret key; the
//! value itself is read with the named `expose()`. Known-bad first: formatting the value of a secret key.

use std::collections::BTreeMap;

use configurant::{Loader, Schema, SchemaError, Value, ValueType};

const SCHEMA: &str = r#"
[project]
name = "demo"
version = "0.1.0"
summary = "demo"
schema_version = 1

[[value]]
key = "server.port"
type = "int"
default = 8080
description = "listen port"

[[value]]
key = "db.password"
type = "string"
secret = true
env = "APP_DB_PASSWORD"
description = "a password"

[[table]]
key = "mount"
description = "directories shared with the job"

[[table.field]]
key = "guest"
type = "path"
description = "where the guest sees it"

[[map]]
key = "labels"
value_type = "string"
description = "labels"
"#;

const CANARY: &str = "hunter2-canary-9f3a";

fn config() -> configurant::Config {
    let schema = Schema::parse(SCHEMA).unwrap();
    let env = BTreeMap::from([("APP_DB_PASSWORD".to_owned(), CANARY.to_owned())]);
    Loader::new(&schema).env(env).build().unwrap()
}

#[test]
fn the_value_of_a_secret_key_prints_as_redacted_under_debug_and_display() {
    let cfg = config();
    let v = cfg.value("db.password").expect("the secret is set");
    let debug = format!("{v:?}");
    let display = format!("{v}");
    let option_debug = format!("{:?}", cfg.value("db.password"));
    for text in [&debug, &display, &option_debug] {
        assert!(!text.contains(CANARY), "the value was not redacted");
        assert!(text.contains("<redacted>"), "no redaction marker");
    }
}

#[test]
fn a_value_that_is_not_secret_prints_as_itself() {
    let cfg = config();
    let v = cfg.value("server.port").expect("the default is set");
    assert_eq!(format!("{v}"), "8080");
    assert!(format!("{v:?}").contains("8080"), "the port is not shown");
    assert!(!v.is_secret(), "the port is marked secret");
    assert_eq!(v.type_of(), ValueType::Int);
}

#[test]
fn the_named_method_reads_the_secret_and_get_still_does() {
    let cfg = config();
    let v = cfg.value("db.password").expect("the secret is set");
    assert!(v.is_secret(), "the password is not marked secret");
    assert_eq!(v.expose(), &Value::String(CANARY.to_owned()));
    assert_eq!(cfg.get::<String>("db.password").unwrap(), CANARY);
}

#[test]
fn an_unset_key_is_none() {
    let schema = Schema::parse(SCHEMA).unwrap();
    let cfg = Loader::new(&schema).build().unwrap();
    assert!(cfg.value("db.password").is_none(), "an unset secret is set");
}

#[test]
fn a_parent_of_a_secret_key_is_not_a_value_and_a_table_or_map_holds_no_secret() {
    let schema = Schema::parse(SCHEMA).unwrap();
    let env = BTreeMap::from([("APP_DB_PASSWORD".to_owned(), CANARY.to_owned())]);
    let file = "[[mount]]\nguest = \"/g\"\n\n[labels]\na = \"b\"\n";
    let cfg = Loader::new(&schema)
        .env(env)
        .file("app.toml", file)
        .build()
        .unwrap();
    assert!(
        cfg.value("db").is_none(),
        "the parent of a secret key is a value"
    );
    let every = [
        format!("{:?}", cfg.value("mount")),
        format!("{:?}", cfg.value("labels")),
        format!("{:?}", cfg.rows("mount")),
        format!("{:?}", cfg.map("labels")),
    ];
    for text in &every {
        assert!(!text.contains(CANARY), "the value was not redacted");
    }
    assert!(
        cfg.value("mount").is_some_and(|v| !v.is_secret()),
        "a table is marked secret"
    );
}

#[test]
fn a_secret_inside_a_table_or_a_map_cannot_be_declared_so_no_parent_value_holds_one() {
    let table = Schema::parse(&SCHEMA.replace(
        "description = \"where the guest sees it\"",
        "description = \"where the guest sees it\"\n\n[[table.field]]\nkey = \"token\"\ntype = \"string\"\nsecret = true\ndescription = \"t\"",
    ))
    .unwrap_err();
    assert_eq!(
        table,
        SchemaError::RowFieldOption {
            table: "mount".into(),
            field: "token".into(),
            option: "secret"
        }
    );
    let map = Schema::parse(&SCHEMA.replace(
        "value_type = \"string\"",
        "value_type = \"string\"\nsecret = true",
    ))
    .unwrap_err();
    assert!(
        matches!(map, SchemaError::Parse(_)),
        "a secret map was accepted"
    );
}

#[test]
fn a_secret_value_inside_a_collection_or_option_prints_redacted() {
    let cfg = config();
    let secret = cfg.value("db.password");
    let port = cfg.value("server.port");
    let list = vec![cfg.value("db.password"), cfg.value("server.port")];
    let map: BTreeMap<&str, Option<configurant::ConfigValue<'_>>> =
        BTreeMap::from([("secret", secret), ("port", port)]);
    let pair = (secret, port);
    let both = [
        format!("{list:?}"),
        format!("{map:?}"),
        format!("{pair:?}"),
        format!("{list:#?}"),
    ];
    for text in &both {
        assert!(!text.contains(CANARY), "the value was not redacted");
        assert!(text.contains("<redacted>"), "no redaction marker");
        assert!(text.contains("8080"), "the plain value is not shown");
    }
    let alone = format!("{secret:?}");
    assert!(!alone.contains(CANARY), "the value was not redacted");
    assert!(alone.contains("<redacted>"), "no redaction marker");
}
