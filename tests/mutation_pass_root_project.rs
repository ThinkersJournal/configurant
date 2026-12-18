// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mutation pass 2026-12-18, `src/project.rs` (`docs/MUTATION.md`): the format names and their parse, which `env` names are usable,
//! a control character in a value, and the source note on a secret.

use std::collections::BTreeMap;

use configurant::{HostFormat, Loader, Schema};

const SCHEMA: &str = r#"
[project]
name = "demo"
version = "0.1.0"
summary = "demo"
schema_version = 1

[[value]]
key = "a.under"
type = "string"
env = "_UNDER"
description = "starts with an underscore"

[[value]]
key = "a.digit"
type = "string"
env = "9DIGIT"
description = "starts with a digit"

[[value]]
key = "a.dash"
type = "string"
env = "A-B"
description = "has a dash"

[[value]]
key = "a.ctl"
type = "string"
env = "CTL"
description = "a control character in the value"

[[value]]
key = "a.secret"
type = "string"
secret = true
env = "SECRET_ONE"
source = "vault:SECRET_ONE"
description = "a secret"
"#;

const FILE: &str =
    "config_version = 1\n[a]\nunder = \"u\"\ndigit = \"d\"\ndash = \"s\"\nctl = \"x\\u0001y\"\n";

fn projection() -> configurant::Projection {
    let schema = Schema::parse(SCHEMA).unwrap();
    let cfg = Loader::new(&schema)
        .env(BTreeMap::new())
        .file("c.toml", FILE)
        .build()
        .unwrap();
    cfg.project()
}

#[test]
fn a_format_has_its_name_and_the_name_finds_it_again() {
    for (f, name) in [
        (HostFormat::Env, "env"),
        (HostFormat::Wrangler, "wrangler"),
        (HostFormat::Compose, "compose"),
    ] {
        assert_eq!(f.name(), name);
        assert_eq!(HostFormat::parse(name), Some(f));
    }
    assert_eq!(HostFormat::parse("yaml"), None);
}

#[test]
fn only_a_usable_environment_name_becomes_a_variable() {
    let p = projection();
    let names: Vec<&str> = p.vars.iter().map(|v| v.name.as_str()).collect();
    assert!(names.contains(&"_UNDER"), "a leading underscore is usable");
    assert!(names.contains(&"CTL"));
    assert!(!names.contains(&"9DIGIT"), "a leading digit is not");
    assert!(!names.contains(&"A-B"), "a dash is not");
    let skipped: Vec<&str> = p.skipped.iter().map(|k| k.key.as_str()).collect();
    assert!(skipped.contains(&"a.digit") && skipped.contains(&"a.dash"));
}

#[test]
fn a_control_character_is_written_as_a_unicode_escape() {
    let p = projection();
    assert!(p.render(HostFormat::Env).contains("CTL=\"x\\u0001y\""));
}

#[test]
fn a_secret_names_its_source_in_env_and_wrangler_and_never_a_value() {
    let p = projection();
    let env = p.render(HostFormat::Env);
    assert!(env.contains("# secret SECRET_ONE (source vault:SECRET_ONE)"));
    let wr = p.render(HostFormat::Wrangler);
    assert!(wr.contains("`wrangler secret put SECRET_ONE` (source vault:SECRET_ONE)"));
}
