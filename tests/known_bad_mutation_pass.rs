// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tests written to kill the survivors of the 2026-12-16 mutation pass (`docs/MUTATION.md`): each one
//! fails when the named mutant is applied to `src/config.rs`.

use std::collections::BTreeMap;

use configurant::{Config, ConfigError, Errors, Loader, Schema};

const SECRET: &str = "hunter2-very-secret";

const SCHEMA: &str = r#"
[project]
name = "demo"
version = "0.1.0"
summary = "a demo"
schema_version = 1
env_prefix = "DEMO_"

[[value]]
key = "server.port"
type = "int"
default = 8080
description = "listen port"
flag = "--port"

[[value]]
key = "server.ratio"
type = "float"
default = 2.5
description = "a ratio"

[[value]]
key = "server.root"
type = "path"
default = "/srv/demo"
description = "a path"

[[value]]
key = "log.verbose"
type = "bool"
default = true
description = "chatty logs"
flag = "--verbose"

[[value]]
key = "db.password"
type = "string"
secret = true
description = "database password"
env = "DEMO_DB_PASSWORD"
"#;

fn schema() -> Schema {
    Schema::parse(SCHEMA).expect("the schema is valid")
}

fn args(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_owned()).collect()
}

fn errors_of(r: Result<Config, Errors>) -> Vec<ConfigError> {
    r.expect_err("the input must be refused").0
}

#[test]
fn typed_access_returns_the_float_the_bool_and_the_path() {
    let s = schema();
    let c = Loader::new(&s).build().expect("loads");
    assert_eq!(c.get::<f64>("server.ratio").unwrap(), 2.5);
    assert!(c.get::<bool>("log.verbose").unwrap());
    assert_eq!(
        c.get::<std::path::PathBuf>("server.root").unwrap(),
        std::path::PathBuf::from("/srv/demo")
    );
}

#[test]
fn typed_access_to_the_wrong_type_is_a_named_error() {
    let s = schema();
    let c = Loader::new(&s).build().expect("loads");
    for (key, ok) in [
        ("server.ratio", c.get::<bool>("server.ratio").is_err()),
        ("log.verbose", c.get::<f64>("log.verbose").is_err()),
        (
            "server.port",
            c.get::<std::path::PathBuf>("server.port").is_err(),
        ),
    ] {
        assert!(ok, "{key} must not read as the wrong type");
    }
    assert!(matches!(
        c.get::<bool>("server.ratio"),
        Err(ConfigError::WrongType {
            expected: "bool",
            ..
        })
    ));
}

#[test]
fn debug_shows_a_plain_value_and_hides_a_secret() {
    let s = schema();
    let env: BTreeMap<String, String> = [("DEMO_DB_PASSWORD".to_owned(), SECRET.to_owned())].into();
    let c = Loader::new(&s).env(env).build().expect("loads");
    let shown = format!("{c:?}");
    assert!(shown.contains("8080"), "a plain value is shown: {shown}");
    assert!(!shown.contains(SECRET), "the secret leaked");
    assert!(shown.contains("db.password"), "the key is still listed");
}

#[test]
fn a_bool_flag_stands_alone_and_does_not_take_the_next_argument() {
    let s = schema();
    // `--verbose` is complete by itself; the next argument is its own flag.
    let c = Loader::new(&s)
        .cli(args(&["--verbose", "--port", "9"]))
        .build()
        .expect("loads");
    assert!(c.get::<bool>("log.verbose").unwrap());
    assert_eq!(c.get::<i64>("server.port").unwrap(), 9);
}

#[test]
fn a_flag_with_no_value_is_named_not_swallowed() {
    let s = schema();
    // At the end of the arguments, and before another flag: both are missing values, never a panic.
    for a in [&["--port"][..], &["--port", "--verbose"][..]] {
        let e = errors_of(Loader::new(&s).cli(args(a)).build());
        assert!(
            e.iter()
                .any(|x| matches!(x, ConfigError::MissingCliValue { flag } if flag == "--port")),
            "{a:?}"
        );
    }
    // And a value that follows is taken.
    let c = Loader::new(&s)
        .cli(args(&["--port", "7"]))
        .build()
        .expect("loads");
    assert_eq!(c.get::<i64>("server.port").unwrap(), 7);
}
