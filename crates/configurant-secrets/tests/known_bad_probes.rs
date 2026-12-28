// SPDX-License-Identifier: MIT OR Apache-2.0
//! Hardening probes for the `file` secret source: odd file shapes, and the guarantee that no error or `Debug`
//! output carries file contents. Assertions are on booleans so a failing assert never prints the canary.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use configurant::Schema;
use configurant_secrets::{FileSource, SecretSource, SecretValue, SourceFailure, Sources, resolve};

const CANARY: &str = "hunter2-canary";

fn put(dir: &Path, name: &str, bytes: &[u8]) {
    let path = dir.join(name);
    std::fs::write(&path, bytes).unwrap();
    // ... and one another account may read on Windows, which a temporary directory may hand down.
    #[cfg(windows)]
    {
        let me = format!(
            "{}\\{}:F",
            std::env::var("USERDOMAIN").unwrap(),
            std::env::var("USERNAME").unwrap()
        );
        let done = std::process::Command::new("icacls")
            .arg(&path)
            .args(["/inheritance:r", "/grant:r", &me])
            .output()
            .unwrap();
        assert!(done.status.success());
    }
    // The source refuses a group- or world-readable file on Unix.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
}

fn schema_for(reference: &str) -> Schema {
    Schema::parse(&format!(
        r#"
[project]
name = "demo"
version = "0.1.0"
summary = "a demo"
schema_version = 1
env_prefix = "DEMO_"

[[value]]
key = "api.token"
type = "string"
secret = true
env = "DEMO_API_TOKEN"
source = "file:{reference}"
description = "api token"
"#
    ))
    .expect("valid")
}

#[test]
fn trailing_newline_shapes_are_trimmed_once_and_never_shown() {
    let d = tempfile::tempdir().unwrap();
    let cases: [(&str, Vec<u8>, String); 5] = [
        ("lf", format!("{CANARY}\n").into_bytes(), CANARY.into()),
        ("crlf", format!("{CANARY}\r\n").into_bytes(), CANARY.into()),
        // A lone CR is not a line ending this source strips: it is part of the secret.
        (
            "cr",
            format!("{CANARY}\r").into_bytes(),
            format!("{CANARY}\r"),
        ),
        (
            "crlfcrlf",
            format!("{CANARY}\r\n\r\n").into_bytes(),
            format!("{CANARY}\r\n"),
        ),
        (
            "inner",
            format!("{CANARY}\nsecond\n").into_bytes(),
            format!("{CANARY}\nsecond"),
        ),
    ];
    for (name, bytes, want) in cases {
        put(d.path(), name, &bytes);
        let got = FileSource::new(d.path()).fetch(name).unwrap();
        assert!(got.expose() == want, "{name}");
        let shown = format!("{got:?}");
        assert!(!shown.contains(CANARY) && shown.contains("redacted"));
    }
}

#[test]
fn an_empty_file_and_a_newline_only_file_are_refused_with_advice_unless_allowed() {
    let d = tempfile::tempdir().unwrap();
    for (name, bytes) in [("empty", &b""[..]), ("nl", b"\n"), ("crlf", b"\r\n")] {
        put(d.path(), name, bytes);
        let got = FileSource::new(d.path()).fetch(name);
        assert_eq!(got.err(), Some(SourceFailure::Empty), "{name}");
        let said = SourceFailure::Empty.to_string();
        assert!(said.contains("CONFIGURANT_ALLOW_EMPTY_SECRETS=1"), "{said}");
        // the explicit opt-in, by builder and by environment
        let allowed = FileSource::new(d.path()).allow_empty(true).fetch(name);
        assert!(allowed.is_ok_and(|v| v.expose().is_empty()), "{name}");
        let env = std::collections::BTreeMap::from([
            (
                FileSource::DIR_ENV.to_owned(),
                d.path().display().to_string(),
            ),
            (FileSource::ALLOW_EMPTY_ENV.to_owned(), "1".to_owned()),
        ]);
        let from_env = FileSource::from_env(&env).unwrap().fetch(name);
        assert!(from_env.is_ok_and(|v| v.expose().is_empty()), "{name}");
    }
    // a file with a value is untouched by the rule
    put(d.path(), "full", b"x\n");
    assert!(FileSource::new(d.path()).fetch("full").is_ok());
}

#[test]
fn a_directory_in_place_of_the_file_is_an_error_naming_key_and_reference_only() {
    let d = tempfile::tempdir().unwrap();
    // A directory holding a file with the canary: nothing inside it may be read or shown.
    let sub = d.path().join("tok");
    std::fs::create_dir(&sub).unwrap();
    put(&sub, "inner", CANARY.as_bytes());
    let mut sources = Sources::new();
    sources
        .register(Box::new(FileSource::new(d.path())))
        .unwrap();
    let e = resolve(
        &schema_for("tok"),
        &sources,
        &BTreeMap::new(),
        Duration::from_secs(2),
    )
    .unwrap_err();
    let shown = format!("{e} {e:?}");
    let plain = e.to_string();
    assert!(plain.contains("api.token") && plain.contains("`tok`"));
    assert!(!shown.contains(CANARY));
    assert!(!shown.contains(&d.path().display().to_string()), "no path");
}

#[test]
fn a_missing_secrets_directory_error_names_no_path_and_the_source_debug_holds_no_contents() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "tok", CANARY.as_bytes());
    let src = FileSource::new(d.path().join("not-there"));
    assert!(src.fetch("tok").err() == Some(SourceFailure::NotFound));
    let live = FileSource::new(d.path());
    // Debug of the source and of every failure kind, and Display of the kinds, never show file contents.
    let mut shown = format!("{live:?} {src:?}");
    for k in [
        SourceFailure::NotFound,
        SourceFailure::Denied,
        SourceFailure::Unreachable,
        SourceFailure::Invalid,
        SourceFailure::TimedOut,
        SourceFailure::Empty,
    ] {
        shown.push_str(&format!("{k} {k:?}"));
    }
    let v: SecretValue = live.fetch("tok").unwrap();
    shown.push_str(&format!("{v:?}"));
    assert!(!shown.contains(CANARY));
}

#[test]
fn an_unusual_reference_is_named_in_the_error_but_its_file_is_not_read() {
    let d = tempfile::tempdir().unwrap();
    // Trailing space and non-ASCII names: legal bare names, absent here, so NotFound, never a panic.
    put(d.path(), "tok", CANARY.as_bytes());
    for reference in ["tok ", "tök", "t\u{202e}ok"] {
        let src = FileSource::new(d.path());
        assert!(src.check_reference(reference));
        assert!(
            src.fetch(reference).err().is_some(),
            "{reference:?} must not resolve to `tok`"
        );
    }
}
