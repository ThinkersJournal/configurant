// SPDX-License-Identifier: MIT OR Apache-2.0
//! Public items the audit of 2026-12-19 found no test naming: `ValueDef::section_title`, `Value::type_of`,
//! `Value::from_toml`, and (feature `persistant-blocking`) the transfer's `run_with_progress`.

use configurant::{Schema, Value, ValueType};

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
key = "name"
type = "string"
default = "x"
description = "a name"

[[value]]
key = "server.host"
type = "string"
default = "h"
section = "Network"
description = "a host"
"#;

fn title_of(key: &str) -> String {
    let schema = Schema::parse(SCHEMA).unwrap();
    schema
        .values()
        .iter()
        .find(|v| v.key == key)
        .expect("the key is in the schema")
        .section_title()
        .to_owned()
}

#[test]
fn a_value_is_listed_under_its_section_else_its_first_key_segment_else_general() {
    assert_eq!(title_of("server.host"), "Network");
    assert_eq!(title_of("server.port"), "server");
    assert_eq!(title_of("name"), "General");
}

#[test]
fn each_value_reports_its_own_type() {
    let cases = [
        (Value::String("a".into()), ValueType::String),
        (Value::Int(1), ValueType::Int),
        (Value::Float(1.5), ValueType::Float),
        (Value::Bool(true), ValueType::Bool),
        (Value::Path("p".into()), ValueType::Path),
        (Value::Enum("e".into()), ValueType::Enum),
        (Value::List(vec!["a".into()]), ValueType::List),
    ];
    for (value, ty) in cases {
        assert_eq!(value.type_of(), ty, "a value reports another type");
    }
}

#[test]
fn a_toml_value_converts_to_the_type_asked_for_or_names_the_type_it_found() {
    let s = |v: &str| toml::Value::String(v.to_owned());
    assert_eq!(
        Value::from_toml(ValueType::String, &s("a")),
        Ok(Value::String("a".into()))
    );
    assert_eq!(
        Value::from_toml(ValueType::Enum, &s("e")),
        Ok(Value::Enum("e".into()))
    );
    assert_eq!(
        Value::from_toml(ValueType::Int, &toml::Value::Integer(7)),
        Ok(Value::Int(7))
    );
    assert_eq!(
        Value::from_toml(ValueType::Float, &toml::Value::Integer(2)),
        Ok(Value::Float(2.0))
    );
    assert_eq!(
        Value::from_toml(ValueType::Bool, &toml::Value::Boolean(true)),
        Ok(Value::Bool(true))
    );
    let list = toml::Value::Array(vec![s("a"), s("b")]);
    assert_eq!(
        Value::from_toml(ValueType::List, &list),
        Ok(Value::List(vec!["a".into(), "b".into()]))
    );
    assert_eq!(
        Value::from_toml(ValueType::Int, &s("7")),
        Err("string"),
        "text is not an integer"
    );
    let mixed = toml::Value::Array(vec![s("a"), toml::Value::Integer(1)]);
    assert_eq!(
        Value::from_toml(ValueType::List, &mixed),
        Err("integer"),
        "a list of strings names its first stranger"
    );
}

use configurant::config::{ExplainLine, ORDER_WITH_SOURCES};
#[cfg(feature = "logging")]
use configurant::modules::logging::Level;
use configurant::{Layer, Loader, Origin};
use std::collections::BTreeMap;

#[test]
fn the_order_with_sources_is_default_file_source_env_cli() {
    assert!(
        ORDER_WITH_SOURCES
            == [
                Layer::Default,
                Layer::File,
                Layer::Source,
                Layer::Env,
                Layer::Cli
            ],
        "the layer order changed"
    );
}

#[test]
fn the_only_schema_version_this_release_reads_is_one() {
    assert_eq!(configurant::schema::SCHEMA_VERSION, 1);
    assert!(Schema::parse(SCHEMA).is_ok(), "version 1 parses");
    let two = SCHEMA.replace("schema_version = 1", "schema_version = 2");
    assert!(Schema::parse(&two).is_err(), "version 2 is refused");
}

#[cfg(feature = "logging")]
#[test]
fn every_logging_level_is_listed_least_verbose_first() {
    assert_eq!(Level::ALL.len(), 6);
    assert!(
        Level::ALL.windows(2).all(|w| w[0] < w[1]),
        "the levels are not in rising order"
    );
}

#[test]
fn an_explain_chain_lists_each_layer_that_set_the_key_with_the_winner_marked() {
    let schema = Schema::parse(SCHEMA).unwrap();
    let env = BTreeMap::from([("APP_PORT".to_owned(), "9000".to_owned())]);
    let schema_env = SCHEMA.replace(
        "key = \"server.port\"\ntype = \"int\"",
        "key = \"server.port\"\ntype = \"int\"\nenv = \"APP_PORT\"",
    );
    let schema = Schema::parse(&schema_env).unwrap_or(schema);
    let cfg = Loader::new(&schema).env(env).build().unwrap();
    let chain: Vec<ExplainLine> = cfg.explain("server.port").unwrap().chain;
    assert!(chain.len() == 2, "default and environment both set it");
    assert!(
        matches!(chain[0].origin, Origin::Default) && !chain[0].wins,
        "the default is listed first and does not win"
    );
    assert!(
        matches!(chain[1].origin, Origin::Env(_)) && chain[1].wins,
        "the environment is listed last and wins"
    );
    assert_eq!(chain[1].shown, "9000");
}
