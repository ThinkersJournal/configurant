// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mutation pass 2026-12-17 (`docs/MUTATION.md`): the Rust reader's text rules, the key guess, the secret test and the
//! report. Every check here is on text and positions; no language server runs.

use std::path::{Path, PathBuf};

use configurant::Schema;
use configurant_scan::rust::{candidates, source_files};
use configurant_scan::{Arg, Candidate, Resolver, ScanError, looks_secret, scan};

const SCHEMA: &str = r#"
[project]
name = "demo"
version = "0.1.0"
summary = "a demo"
schema_version = 1
env_prefix = "APP_"

[[value]]
key = "server.port"
type = "int"
default = 8080
description = "listen port"
"#;

fn cands(text: &str) -> Vec<Candidate> {
    candidates(Path::new("src/main.rs"), text)
}

fn default_of(text: &str) -> Option<String> {
    let c = cands(text);
    assert_eq!(c.len(), 1, "one read in {text}");
    c[0].default.clone()
}

#[test]
fn a_candidate_has_the_line_and_utf16_column_of_its_identifier() {
    let text = "fn f() {\n    let é = std::env::var(\"A_B\").unwrap_or(\"x\");\n}\n";
    let c = cands(text);
    assert_eq!(c.len(), 1);
    let line = text.lines().nth(1).unwrap();
    let col = line[..line.find("var(").unwrap()].encode_utf16().count() as u32;
    assert_eq!((c[0].line, c[0].col), (1, col));
    assert_eq!(c[0].arg, Arg::Literal("A_B".to_owned()));
    assert_eq!(c[0].default.as_deref(), Some("x"));
    // The third line, after two newlines.
    let c = cands("\n\nlet _ = env::var(\"Z\");\n");
    assert_eq!(c[0].line, 2);
}

#[test]
fn a_read_after_a_comment_marker_on_its_line_is_not_a_candidate() {
    assert!(cands("// env::var(\"A\")\n").is_empty());
    assert_eq!(
        cands("let _ = env::var(\"A\"); // env::var(\"B\")\n").len(),
        1
    );
}

#[test]
fn the_second_argument_of_a_macro_does_not_hide_the_name() {
    let c = cands("let _ = env!(\"A_B\", \"set A_B\");\n");
    assert_eq!(c.len(), 1);
    assert_eq!(c[0].arg, Arg::Literal("A_B".to_owned()));
    // A name with a computed or escaped or multi-line form is dynamic, never guessed.
    for bad in [
        "let _ = env::var(name);\n",
        "let _ = env::var(\"A\\nB\");\n",
        "let _ = env::var(\"A\nB\");\n",
        "let _ = env::var(\"A\" + x);\n",
    ] {
        let c = cands(bad);
        assert_eq!(c.len(), 1, "{bad}");
        assert_eq!(c[0].arg, Arg::Dynamic, "{bad}");
    }
}

#[test]
fn only_a_function_read_takes_a_default_and_the_default_has_a_known_shape() {
    assert_eq!(
        default_of("env::var(\"A\").unwrap_or(\"x\")"),
        Some("x".into())
    );
    assert_eq!(
        default_of("env::var(\"A\").ok().unwrap_or(\"x\")"),
        Some("x".into())
    );
    assert_eq!(
        default_of("env::var(\"A\").unwrap_or(8080)"),
        Some("8080".into())
    );
    assert_eq!(
        default_of("env::var(\"A\").unwrap_or(1_000)"),
        Some("1000".into())
    );
    assert_eq!(
        default_of("env::var(\"A\").unwrap_or(true)"),
        Some("true".into())
    );
    assert_eq!(
        default_of("env::var(\"A\").unwrap_or(false)"),
        Some("false".into())
    );
    assert_eq!(
        default_of("env::var(\"A\").unwrap_or(-5)"),
        Some("-5".into())
    );
    assert_eq!(default_of("env::var(\"A\").unwrap_or(1.5)"), None);
    assert_eq!(default_of("env::var(\"A\").unwrap_or(some_fn())"), None);
    assert_eq!(default_of("env::var(\"A\").unwrap_or_default()"), None);
    // A macro read is not a function: no default is taken from what follows it.
    assert_eq!(default_of("env!(\"A\").unwrap_or(\"x\")"), None);
}

#[test]
fn source_files_lists_rust_files_sorted_and_skips_the_rest() {
    let root = std::env::temp_dir().join(format!("cfg-scan-mut-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("src").join("b.rs"), "").unwrap();
    std::fs::write(root.join("src").join("a.rs"), "").unwrap();
    std::fs::write(root.join("src").join("notes.txt"), "").unwrap();
    let files = source_files(&root).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    let names: Vec<_> = files
        .iter()
        .map(|p| p.file_name().unwrap().to_owned())
        .collect();
    assert_eq!(names, ["a.rs", "b.rs"]);
}

#[test]
fn a_name_that_holds_a_secret_is_recognised_by_word_or_by_its_ending() {
    for yes in [
        "DB_PASSWORD",
        "api_token",
        "SIGNING_KEY",
        "BASIC_AUTH",
        "SENTRY_DSN",
    ] {
        assert!(looks_secret(yes), "{yes}");
    }
    for no in ["APP_HOST", "KEYBOARD", "AUTHOR", "LOG_LEVEL"] {
        assert!(!looks_secret(no), "{no}");
    }
}

struct Answers(Vec<&'static str>);

impl Resolver for Answers {
    fn definition(
        &mut self,
        _file: &Path,
        _text: &str,
        _line: u32,
        _col: u32,
    ) -> Result<Option<String>, ScanError> {
        Ok(Some(self.0.remove(0).to_owned()))
    }
}

const STD: &str = "/rust/library/std/src/env.rs";

fn scan_text(name: &str, source: &str, answers: Vec<&'static str>) -> configurant_scan::Proposals {
    let root: PathBuf =
        std::env::temp_dir().join(format!("cfg-scan-mut-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("src").join("main.rs"), source).unwrap();
    let schema = Schema::parse(SCHEMA).unwrap();
    let out = scan(&root, &schema, &mut Answers(answers));
    let _ = std::fs::remove_dir_all(&root);
    out.unwrap()
}

fn keys(source: &str, n: usize) -> Vec<(String, String)> {
    let p = scan_text("keys", source, vec![STD; n]);
    p.proposals
        .iter()
        .map(|p| (p.env.clone(), p.key.clone()))
        .collect()
}

#[test]
fn the_guessed_key_splits_at_the_first_underscore_after_the_prefix() {
    let got = keys(
        "fn f() { env::var(\"APP_HOST\"); env::var(\"HOST\"); env::var(\"A_B_C\"); env::var(\"APP_\"); env::var(\"_X\"); env::var(\"X_\"); }\n",
        6,
    );
    let key = |env: &str| got.iter().find(|(e, _)| e == env).map(|(_, k)| k.as_str());
    assert_eq!(key("APP_HOST"), Some("app.host"), "{got:?}");
    assert_eq!(key("HOST"), Some("app.host"), "{got:?}");
    assert_eq!(key("A_B_C"), Some("a.b_c"), "{got:?}");
    assert_eq!(key("APP_"), Some("app.app_"), "{got:?}");
    assert_eq!(key("_X"), Some("app._x"), "{got:?}");
    assert_eq!(key("X_"), Some("app.x_"), "{got:?}");
}

#[test]
fn the_report_names_dynamic_reads_and_look_alikes_only_when_there_are_some() {
    let plain = scan_text(
        "plain",
        "fn f() { env::var(\"APP_PORT\").unwrap_or(\"9\"); }\n",
        vec![STD],
    );
    let r = plain.report();
    assert!(r.contains("APP_PORT -> "), "{r}");
    assert!(r.contains("(string)") || r.contains("(int)"), "{r}");
    assert!(!r.contains("computed name"), "{r}");
    assert!(!r.contains("look-alike"), "{r}");

    let busy = scan_text(
        "busy",
        "fn f() { env::var(name); env::var(\"OWN\"); }\n",
        vec![STD, "/project/own.rs"],
    );
    let r = busy.report();
    assert!(
        r.contains("reads with a computed name (not proposed): "),
        "{r}"
    );
    assert!(
        r.contains("1 look-alike reads resolve to something other"),
        "{r}"
    );
}
