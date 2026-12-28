// SPDX-License-Identifier: MIT OR Apache-2.0
//! The README's statements about the command line, `configurant project --from-env` and the key check's
//! known limits, each pinned by a test.

use std::process::Command;

use configurant::{ConfigError, Loader, Schema, keycheck::check_source};

const SCHEMA: &str = r#"
[project]
name = "demo"
version = "0.1.0"
summary = "a demo"
schema_version = 1

[[value]]
key = "log.verbose"
type = "bool"
default = false
description = "chatty logs"
flag = "--verbose"

[[value]]
key = "server.port"
type = "int"
default = 8080
env = "DEMO_PORT"
description = "listen port"
"#;

fn schema() -> Schema {
    Schema::parse(SCHEMA).expect("the schema is valid")
}

#[test]
fn a_bool_flag_followed_by_a_separate_false_is_an_unexpected_argument() {
    let s = schema();
    let args = ["--verbose", "false"].map(str::to_owned).to_vec();
    let errors = Loader::new(&s)
        .cli(args)
        .build()
        .expect_err("the stray argument is refused")
        .0;
    assert_eq!(errors.len(), 1, "exactly one error");
    assert!(
        matches!(errors[0], ConfigError::UnexpectedArgument { index: 1 }),
        "the stray argument is named by its position"
    );
}

fn project(from_env: bool) -> String {
    let dir =
        std::env::temp_dir().join(format!("configurant-readme-claims-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a temp dir");
    let schema_path = dir.join("configurant.toml");
    std::fs::write(&schema_path, SCHEMA).expect("the schema is written");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_configurant"));
    cmd.args(["project"])
        .arg(&schema_path)
        .args(["--format", "env"]);
    if from_env {
        cmd.arg("--from-env");
    }
    cmd.env_clear().env("DEMO_PORT", "9000");
    if let Some(root) = std::env::var_os("SystemRoot") {
        cmd.env("SystemRoot", root);
    }
    let out = cmd.output().expect("the binary runs");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(out.status.success(), "the command succeeds");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn project_reads_the_process_environment_only_with_from_env() {
    let without = project(false);
    assert!(
        without.contains("8080") && !without.contains("9000"),
        "defaults only"
    );
    let with = project(true);
    assert!(
        with.contains("9000") && !with.contains("8080"),
        "the environment wins"
    );
}

#[test]
fn another_types_value_rows_and_explain_with_a_literal_are_reported_as_ours() {
    let s = schema();
    let src = "let a = other.value(\"nonesuch.one\");\nlet b = other.rows(\"nonesuch.two\");\nlet c = other.explain(\"nonesuch.three\");\n";
    let r = check_source(&s, "a.rs", src);
    let keys: Vec<&str> = r.unknown.iter().map(|u| u.key.as_str()).collect();
    assert_eq!(
        keys,
        ["nonesuch.one", "nonesuch.two", "nonesuch.three"],
        "all three are reported"
    );
}

const README: &str = include_str!("../README.md");

#[test]
fn config_value_is_an_option_and_the_readme_says_so() {
    let schema = Schema::parse(
        r#"
[project]
name = "demo"
version = "0.1.0"
summary = "a demo"
schema_version = 1

[[value]]
key = "api.token"
type = "string"
secret = true
env = "API_TOKEN"
description = "API token"
"#,
    )
    .expect("the schema is valid");
    let unset = Loader::new(&schema).build().expect("a secret may be unset");
    assert!(unset.value("api.token").is_none(), "no layer set it");
    let env = std::collections::BTreeMap::from([("API_TOKEN".to_owned(), "x-1".to_owned())]);
    let set = Loader::new(&schema)
        .env(env)
        .build()
        .expect("the secret is set");
    let shown = set.value("api.token").expect("a layer set it");
    assert_eq!(format!("{shown}"), "<redacted>");
    assert_eq!(format!("{shown:?}"), "<redacted>");
    let line = README
        .lines()
        .find(|l| l.contains("config.value(\"api.token\")"))
        .expect("the README shows the call");
    assert!(
        line.contains("`Option<ConfigValue>`"),
        "the README names the return type, `Option<ConfigValue>`"
    );
}

#[test]
fn keys_with_a_source_directory_that_does_not_exist_exits_2() {
    let dir = std::env::temp_dir().join(format!("configurant-readme-keys-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a temp dir");
    let schema_path = dir.join("configurant.toml");
    std::fs::write(&schema_path, SCHEMA).expect("the schema is written");
    let out = Command::new(env!("CARGO_BIN_EXE_configurant"))
        .arg("keys")
        .arg(&schema_path)
        .arg(dir.join("no-such-dir"))
        .output()
        .expect("the binary runs");
    assert_eq!(
        out.status.code(),
        Some(2),
        "an unreadable directory is exit 2"
    );
    assert!(
        README.contains("the source directory, which must exist"),
        "the README says the source directory must exist"
    );
}

#[test]
fn deserialize_hands_a_secret_to_your_struct_and_an_unset_key_is_a_missing_field() {
    #[derive(serde::Deserialize)]
    struct Settings {
        api: Api,
    }
    #[derive(serde::Deserialize)]
    struct Api {
        token: String,
    }
    let schema = Schema::parse(
        r#"
[project]
name = "demo"
version = "0.1.0"
summary = "a demo"
schema_version = 1

[[value]]
key = "api.token"
type = "string"
secret = true
env = "API_TOKEN"
description = "API token"
"#,
    )
    .expect("the schema is valid");
    let env = std::collections::BTreeMap::from([("API_TOKEN".to_owned(), "x-1".to_owned())]);
    let set = Loader::new(&schema).env(env).build().expect("set");
    let settings: Settings = set.deserialize().expect("the struct is filled");
    assert_eq!(
        settings.api.token, "x-1",
        "the secret arrives as plain text"
    );
    let unset = Loader::new(&schema).build().expect("a secret may be unset");
    let err = unset
        .deserialize::<Settings>()
        .err()
        .expect("an unset key is a missing field");
    assert!(
        matches!(err, ConfigError::Deserialize { .. }),
        "a Deserialize error"
    );
    assert!(
        README.contains("the secret arrives in your struct as plain text"),
        "the README says the secret is plain text in the struct"
    );
    assert!(
        README.contains("an unset key is a `Deserialize` error naming the missing field"),
        "the README says an unset key is a missing-field error"
    );
}

#[test]
fn the_first_snippet_says_what_its_schema_is() {
    let readme = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md"))
        .expect("the README is readable");
    assert!(
        readme.contains("schema is the inline TOML above"),
        "the README does not say what the first snippet's schema is"
    );
    assert!(
        readme.contains("one value, `server.port`, default `8080`"),
        "the README does not name the first snippet's one value"
    );
}

#[test]
fn the_readme_names_the_ci_step_that_runs_the_first_snippet() {
    let readme = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md"))
        .expect("the README is readable");
    assert!(
        readme.contains("the `cargo test` step of the `build-test` job calls its `main`"),
        "the README does not name the CI step that runs the first snippet"
    );
}
