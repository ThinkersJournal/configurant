// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mutation pass 2026-12-18, `src/value.rs` (`docs/MUTATION.md`): an integer reads as a float, and a message that quotes a secret is
//! withheld while one that does not stays readable.

use std::collections::BTreeMap;

use configurant::{Loader, Schema};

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
"#;

const SECRET: &str = "hunter2-canary-9f3a";

fn config() -> configurant::Config {
    let schema = Schema::parse(SCHEMA).unwrap();
    let env = BTreeMap::from([("APP_DB_PASSWORD".to_owned(), SECRET.to_owned())]);
    Loader::new(&schema).env(env).build().unwrap()
}

#[test]
fn an_integer_value_reads_as_a_float() {
    let cfg = config();
    assert_eq!(cfg.get::<f64>("server.port").unwrap(), 8080.0);
}

#[test]
fn a_failed_read_into_a_struct_quotes_no_secret_and_stays_readable_otherwise() {
    #[derive(Debug, serde::Deserialize)]
    #[allow(dead_code)]
    struct Wrong {
        server: Server,
    }
    #[derive(Debug, serde::Deserialize)]
    #[allow(dead_code)]
    struct Server {
        port: String,
    }
    #[derive(Debug, serde::Deserialize)]
    #[allow(dead_code)]
    struct Leaky {
        db: Db,
    }
    #[derive(Debug, serde::Deserialize)]
    #[allow(dead_code)]
    struct Db {
        password: u16,
    }
    let cfg = config();
    let plain = cfg.deserialize::<Wrong>().unwrap_err().to_string();
    assert!(
        plain.contains("invalid type"),
        "an error that quotes no secret stays readable"
    );
    let leaky = cfg.deserialize::<Leaky>().unwrap_err().to_string();
    assert!(!leaky.contains(SECRET), "the secret is withheld");
}
