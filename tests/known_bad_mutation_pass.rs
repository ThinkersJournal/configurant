// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tests written to kill the survivors of the 2026-12-16 mutation pass (`docs/MUTATION.md`): each one
//! fails when the named mutant is applied to `src/config.rs`.

use std::collections::BTreeMap;

use configurant::{Config, ConfigError, Errors, Loader, Mount, Schema, SchemaError};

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
    // The `=` form carries the value.
    let c = Loader::new(&s)
        .cli(args(&["--verbose=false"]))
        .build()
        .expect("loads");
    assert!(!c.get::<bool>("log.verbose").unwrap());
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

// ---- pass B: schema.rs ------------------------------------------------------------------------

fn value_schema(extra: &str) -> String {
    format!("[project]\nname='x'\nversion='1'\nsummary=''\nschema_version=1\n{extra}")
}

#[test]
fn a_flag_is_refused_for_each_one_way_it_can_be_wrong() {
    // Mutation pass 2026-12-16: each `||` in the flag test survived being an `&&`; a flag that breaks
    // exactly one rule must still be refused.
    for flag in ["-abc", "--", "--a=b", "--a b"] {
        let text = value_schema(&format!(
            "[[value]]\nkey='a.b'\ntype='int'\ndescription='d'\nflag='{flag}'\n"
        ));
        assert!(
            matches!(Schema::parse(&text), Err(SchemaError::BadFlag(_))),
            "flag {flag}"
        );
    }
    let ok = value_schema("[[value]]\nkey='a.b'\ntype='int'\ndescription='d'\nflag='--abc'\n");
    assert!(Schema::parse(&ok).is_ok());
}

#[test]
fn an_integer_is_not_below_the_same_number_written_as_a_float() {
    // Mutation pass 2026-12-16: `x > floor` in `cmp_int_float` survived being `true` and `>=`.
    let text = value_schema(
        "[[value]]\nkey='a.b'\ntype='int'\ndescription='d'\nmin=5.0\nmax=5.0\ndefault=5\n",
    );
    let s = Schema::parse(&text).expect("an int may be bounded by a float");
    assert!(Loader::new(&s).build().is_ok(), "5 is within 5.0 to 5.0");
}

#[test]
fn a_parse_error_names_its_line_and_column() {
    // Mutation pass 2026-12-16: the line and column arithmetic in `without_source` survived.
    let e =
        Schema::parse("[project]\nname = 'x'\nversion = 'a'\nbogus line\n").expect_err("not TOML");
    let shown = e.to_string();
    assert!(
        shown.contains("(line 4, column 7)"),
        "the error names its line and column"
    );
}

#[test]
fn colliding_section_titles_get_numbered_step_ids() {
    // Mutation pass 2026-12-16: the numbering in `effective_steps` survived (`+=` as `-=` and `*=`).
    let text = value_schema(
        "[[value]]\nkey='a.one'\ntype='int'\ndescription='d'\nsection='Hello, World!'\n\
         [[value]]\nkey='b.two'\ntype='int'\ndescription='d'\nsection='hello world'\n\
         [[value]]\nkey='c.three'\ntype='int'\ndescription='d'\nsection='  hello--world  '\n",
    );
    let s = Schema::parse(&text).expect("parses");
    let steps = s.effective_steps();
    let ids: Vec<&str> = steps.iter().map(|x| x.id.as_str()).collect();
    assert_eq!(ids, ["hello-world", "hello-world-2", "hello-world-3"]);
}

const FRAGMENT: &str = r#"
[fragment]
name = "webhost"
version = "1.0.0"
summary = "web host options"
schema_version = 1

[[value]]
key = "port"
type = "int"
default = 8080
description = "listen port"
"#;

#[test]
fn a_mount_override_may_set_no_other_field() {
    // Mutation pass 2026-12-16: seven of the `||` between the refused fields survived being `&&`.
    for extra in [
        "min = 1",
        "max = 9",
        "choices = ['a']",
        "secret = true",
        "env = 'OTHER'",
        "source = 'vault'",
        "flag = '--other'",
        "restart = true",
        "provider = 'ports'",
        "privileged = 'x'",
        "required = true",
        "section = 'S'",
        "advanced = true",
    ] {
        let app = value_schema(&format!(
            "[[value]]\nkey='webhost.port'\ntype='int'\ndescription='x'\n{extra}\n"
        ));
        let r = Schema::parse_with(&app, &[Mount::new("webhost", FRAGMENT)]);
        assert!(
            matches!(r, Err(SchemaError::MountOverride { .. })),
            "{extra}"
        );
    }
}
