// SPDX-License-Identifier: MIT OR Apache-2.0
//! `configurant set`, run for real against the example schema.

use std::path::PathBuf;
use std::process::{Command, Output};

const SCHEMA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/configurant.toml");
const SECRET: &str = "s3cr3t-value";

fn run(args: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_configurant"));
    cmd.args(args);
    cmd.env_clear();
    if let Some(root) = std::env::var_os("SystemRoot") {
        cmd.env("SystemRoot", root);
    }
    cmd.env("DEMO_DB_PASSWORD", SECRET);
    cmd.envs(envs.iter().copied());
    cmd.output().expect("the binary runs")
}

fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn err(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("configurant-set-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

const OLD: &str = "config_version = 1\n# mine\n[server]\nport = 9000 # kept\n";

#[test]
fn set_prints_by_default_and_writes_only_when_told_keeping_a_backup() {
    let file = scratch("write").join("app.toml");
    std::fs::write(&file, OLD).unwrap();
    let f = file.to_str().unwrap();

    let o = run(&["set", SCHEMA, f, "server.port=9100"], &[]);
    assert!(o.status.success(), "{}", err(&o));
    assert_eq!(out(&o), OLD.replace("9000", "9100"));
    assert_eq!(std::fs::read_to_string(&file).unwrap(), OLD);

    let o = run(&["set", SCHEMA, f, "server.port=9100", "--write"], &[]);
    assert!(o.status.success(), "{}", err(&o));
    assert_eq!(out(&o), "");
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        OLD.replace("9000", "9100")
    );
    let bak = file.with_file_name("app.toml.bak");
    assert_eq!(std::fs::read_to_string(bak).unwrap(), OLD);
}

#[test]
fn set_creates_a_missing_file() {
    let file = scratch("new").join("app.toml");
    let o = run(
        &[
            "set",
            SCHEMA,
            file.to_str().unwrap(),
            "server.port=9100",
            "--write",
        ],
        &[],
    );
    assert!(o.status.success(), "{}", err(&o));
    let t = std::fs::read_to_string(&file).unwrap();
    assert!(
        t.contains("port = 9100") && t.contains("config_version = "),
        "{t}"
    );
}

#[test]
fn a_variable_that_already_holds_the_value_does_not_stop_the_write_and_is_named() {
    let file = scratch("env").join("app.toml");
    std::fs::write(&file, OLD).unwrap();
    let o = run(
        &[
            "set",
            SCHEMA,
            file.to_str().unwrap(),
            "server.port=9100",
            "--write",
        ],
        &[("DEMO_PORT", "9100")],
    );
    assert!(o.status.success(), "{}", err(&o));
    assert!(std::fs::read_to_string(&file).unwrap().contains("9100"));
    assert!(err(&o).contains("DEMO_PORT"), "{}", err(&o));
}

#[test]
fn a_refused_set_changes_nothing_and_never_shows_a_secret() {
    let file = scratch("refused").join("app.toml");
    std::fs::write(&file, OLD).unwrap();
    let f = file.to_str().unwrap();
    let pair = format!("db.password={SECRET}-typed");
    let bare = format!("{SECRET}-bare");
    let cases: [(&[&str], &str); 5] = [
        (&[&pair], "db.password"),
        (&["server.port=9100", &bare], "KEY=VALUE"),
        (&["server.prot=9100"], "did you mean `server.port`"),
        (&["server.port=9100", "server.port=0"], "server.port"),
        (&["server.port=9100", "server.port=9200"], "twice"),
    ];
    for (pairs, want) in cases {
        let mut args = vec!["set", SCHEMA, f, "--write"];
        args.extend_from_slice(pairs);
        let o = run(&args, &[]);
        assert_eq!(o.status.code(), Some(2), "{pairs:?}: {}", err(&o));
        assert!(err(&o).contains(want), "{pairs:?}: {}", err(&o));
        assert!(
            !format!("{}{}", out(&o), err(&o)).contains(SECRET),
            "{pairs:?}"
        );
        assert_eq!(std::fs::read_to_string(&file).unwrap(), OLD, "{pairs:?}");
    }
}

#[test]
fn a_value_already_in_force_writes_nothing() {
    let file = scratch("same").join("app.toml");
    std::fs::write(&file, OLD).unwrap();
    let o = run(
        &[
            "set",
            SCHEMA,
            file.to_str().unwrap(),
            "server.port=9000",
            "--write",
        ],
        &[],
    );
    assert!(o.status.success(), "{}", err(&o));
    assert!(err(&o).contains("nothing to change"), "{}", err(&o));
    assert!(!file.with_file_name("app.toml.bak").exists());
}
