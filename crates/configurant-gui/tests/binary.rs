// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mutation pass 2026-12-17 (`docs/MUTATION.md`): the command line's refusals, which happen before the screen is taken
//! over, so they run without a terminal. Each is a non-zero exit with one line on stderr that names the cause.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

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

fn dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cfg-gui-bin-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_configurant-gui"))
        .args(args)
        .output()
        .unwrap()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn path(p: &Path) -> &str {
    p.to_str().unwrap()
}

fn schema_in(d: &Path) -> PathBuf {
    let s = d.join("schema.toml");
    std::fs::write(&s, SCHEMA).unwrap();
    s
}

#[test]
fn a_schema_that_cannot_be_read_is_refused_with_exit_2() {
    let d = dir("noschema");
    let o = run(&[
        path(&d.join("missing.toml")),
        "--file",
        path(&d.join("c.toml")),
    ]);
    assert_eq!(o.status.code(), Some(2));
    let e = stderr(&o);
    assert!(
        e.starts_with("configurant-gui: cannot read "),
        "stderr names the cause"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_schema_that_does_not_parse_is_refused_with_exit_2() {
    let d = dir("badschema");
    let s = d.join("schema.toml");
    std::fs::write(&s, "this is = not [a schema").unwrap();
    let o = run(&[path(&s), "--file", path(&d.join("c.toml"))]);
    assert_eq!(o.status.code(), Some(2));
    assert!(
        stderr(&o).starts_with("configurant-gui: "),
        "stderr names the cause"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_config_path_that_is_not_a_file_is_refused_but_a_missing_one_is_fine() {
    let d = dir("cfgpath");
    let s = schema_in(&d);
    // A directory cannot be read as a file: refused, and the message names the cause.
    let o = run(&[path(&s), "--file", path(&d)]);
    assert_eq!(o.status.code(), Some(2));
    assert!(stderr(&o).contains("cannot read"), "stderr names the cause");
    // A file that does not exist yet is created later, so the run goes on to the next check (here a refused endpoint).
    let o = run(&[
        path(&s),
        "--file",
        path(&d.join("new.toml")),
        "--endpoint",
        "nonsense",
    ]);
    assert_eq!(o.status.code(), Some(2));
    assert!(
        stderr(&o).contains("--endpoint wants ID=ANSWER"),
        "stderr names the cause"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn an_endpoint_answer_that_is_wrong_is_refused_and_never_echoed() {
    let d = dir("endpoint");
    let s = schema_in(&d);
    let f = d.join("c.toml");
    let base = [path(&s), "--file", path(&f), "--endpoint"];
    let with = |a: &str| {
        let mut v = base.to_vec();
        v.push(a);
        run(&v)
    };
    let o = with("no-such-backend=/tmp/x");
    assert_eq!(o.status.code(), Some(2));
    assert!(
        stderr(&o).contains("is not offered by this build"),
        "stderr names the cause"
    );
    let o = with("fs=postgres://appuser:hunter2@db.internal/prod");
    assert_eq!(o.status.code(), Some(2));
    let e = stderr(&o);
    assert!(e.contains("--endpoint for `fs`"), "stderr names the cause");
    assert!(
        !e.contains("hunter2") && !e.contains("db.internal"),
        "the answer was echoed"
    );
    let _ = std::fs::remove_dir_all(&d);
}
