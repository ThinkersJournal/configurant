// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mutation pass 2026-12-19 (`docs/MUTATION.md`): the start-up helpers of the `configurant-gui` binary, which now live in
//! `launch` so a test can call them: the `--endpoint` answers, the PersistAnt module built from the flags, and the write.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use configurant::edit::{Confirmed, Session};
use configurant::persistant::{Durability, PersistantModule};
use configurant::{Loader, Module, Needs, Schema, Value};
use configurant_gui::launch;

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

const CANARY: &str = "hunter2-canary-4c1d";

/// A scratch directory that is removed when the test ends.
struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn dir() -> Dir {
    static N: AtomicU32 = AtomicU32::new(0);
    let p = std::env::temp_dir().join(format!(
        "configurant-mp-launch-gui-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    Dir(p)
}

fn confirmed() -> Confirmed {
    let schema = Schema::parse(SCHEMA).unwrap();
    let config = Loader::new(&schema).env(BTreeMap::new()).build().unwrap();
    let mut session = Session::new(&config, None);
    session.stage("server.port", "9001").unwrap();
    session.review().confirm()
}

fn module() -> PersistantModule {
    launch::persistant_module(Durability::Process, &Needs::default())
}

fn needs(required: &[&str], order: &[&str]) -> Needs {
    Needs {
        required: required.iter().map(|s| (*s).to_owned()).collect(),
        order: order.iter().map(|s| (*s).to_owned()).collect(),
    }
}

fn backend() -> Value {
    Value::String("fs".into())
}

#[test]
fn a_module_with_no_needs_accepts_a_backend_this_build_offers() {
    assert_eq!(module().validate(&backend()), Ok(()));
}

#[test]
fn needs_that_ask_for_something_are_applied_to_the_module() {
    // A capability name that is not valid cannot be turned into a gate, so a module that carries the needs refuses every value.
    let bad = "not a capability";
    let required = launch::persistant_module(Durability::Process, &needs(&[bad], &[]));
    assert!(required.validate(&backend()).is_err(), "required needs");
    let order = launch::persistant_module(Durability::Process, &needs(&[], &[bad]));
    assert!(order.validate(&backend()).is_err(), "an order of needs");
}

#[test]
fn an_endpoint_without_an_equals_sign_is_refused() {
    let e = launch::endpoint_answers(&module(), &["fs".to_owned()]).unwrap_err();
    assert_eq!(e, "--endpoint wants ID=ANSWER");
}

#[test]
fn an_endpoint_for_a_backend_this_build_does_not_offer_is_refused_by_name() {
    let e = launch::endpoint_answers(&module(), &["nosuch=/tmp/x".to_owned()]).unwrap_err();
    assert!(e.contains("`nosuch`"), "names the backend");
    assert!(e.contains("is not offered by this build"), "says why");
}

#[test]
fn an_endpoint_answer_that_is_wrong_is_refused_and_never_echoed() {
    // `fs` opens from a path, so a URL is refused; the answer, which may hold a secret, is not in the error.
    let url = format!("https://user:{CANARY}@db.internal/prod");
    let e = launch::endpoint_answers(&module(), &[format!("fs={url}")]).unwrap_err();
    assert_eq!(
        e,
        "--endpoint for `fs`: this backend opens from a path, not a URL"
    );
    assert!(!e.contains(CANARY), "a secret in an answer is not echoed");
}

#[test]
fn a_bad_answer_after_a_good_one_is_still_refused() {
    let d = dir();
    let good = format!("fs={}", d.0.join("store").display());
    let e = launch::endpoint_answers(&module(), &[good, "nosuch=/x".to_owned()]).unwrap_err();
    assert!(e.contains("`nosuch`"), "the second answer is checked too");
}

#[test]
fn good_answers_are_kept_by_backend_and_no_answers_is_fine() {
    assert!(launch::endpoint_answers(&module(), &[]).unwrap().is_empty());
    let d = dir();
    let answer = d.0.join("store").display().to_string();
    let got = launch::endpoint_answers(&module(), &[format!("fs={answer}")]).unwrap();
    assert_eq!(got.get("fs"), Some(&answer));
    assert_eq!(got.len(), 1);
}

#[test]
fn a_new_file_is_written_and_no_backup_is_made() {
    let d = dir();
    let file = d.0.join("app.toml");
    launch::write(&file, "", &confirmed()).unwrap();
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(text.contains("9001"), "the confirmed value is in the file");
    assert!(!d.0.join("app.toml.bak").exists(), "nothing to back up");
}

#[test]
fn an_existing_file_is_saved_to_bak_first_and_a_taken_bak_refuses_the_write() {
    let d = dir();
    let file = d.0.join("app.toml");
    let before = "[server]\nport = 1\n";
    std::fs::write(&file, before).unwrap();
    launch::write(&file, before, &confirmed()).unwrap();
    assert_eq!(
        std::fs::read_to_string(d.0.join("app.toml.bak")).unwrap(),
        before,
        "the old text is kept"
    );
    assert!(std::fs::read_to_string(&file).unwrap().contains("9001"));
    // a second write finds the backup in the way and changes nothing
    let now = std::fs::read_to_string(&file).unwrap();
    assert!(
        launch::write(&file, &now, &confirmed()).is_err(),
        "bak exists"
    );
    assert_eq!(std::fs::read_to_string(&file).unwrap(), now);
}

#[test]
fn text_that_does_not_parse_is_an_error_and_writes_nothing() {
    let d = dir();
    let file = d.0.join("app.toml");
    let broken = "this is = = not toml";
    std::fs::write(&file, broken).unwrap();
    assert!(launch::write(&file, broken, &confirmed()).is_err());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), broken);
    assert!(!d.0.join("app.toml.bak").exists());
}
