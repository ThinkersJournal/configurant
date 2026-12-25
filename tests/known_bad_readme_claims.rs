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
