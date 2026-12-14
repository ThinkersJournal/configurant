// SPDX-License-Identifier: MIT OR Apache-2.0
//! Known-bad inputs for scan assist, against a scripted resolver (no language server): each rule starts here
//! as a failing test. The real server is in `real_rust_analyzer.rs`.

use std::path::{Path, PathBuf};

use configurant::Schema;
use configurant::schema_edit::add_value;
use configurant_scan::{Language, Resolver, ScanError, scan, scan_lang};

const STD_ENV: &str = "/home/u/.rustup/toolchains/t/lib/rustlib/src/rust/library/std/src/env.rs";

/// Answers every query with one fixed reply.
struct Fixed(Result<Option<String>, ScanError>);

impl Resolver for Fixed {
    fn definition(
        &mut self,
        _: &Path,
        _: &str,
        _: u32,
        _: u32,
    ) -> Result<Option<String>, ScanError> {
        self.0.clone()
    }
}

fn std_env() -> Fixed {
    Fixed(Ok(Some(STD_ENV.to_owned())))
}

struct Tree(PathBuf);

impl Tree {
    fn new(name: &str, files: &[(&str, &str)]) -> Tree {
        let dir = std::env::temp_dir().join(format!("cfg-scan-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (rel, text) in files {
            let p = dir.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        Tree(dir)
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const SCHEMA: &str = r#"
[project]
name = "t"
version = "1.0.0"
schema_version = 1

[[value]]
key = "server.port"
type = "int"
default = 8080
description = "listen port"
env = "T_PORT"
"#;

fn schema() -> Schema {
    Schema::parse(SCHEMA).unwrap()
}

#[test]
fn a_literal_read_is_proposed_with_its_site_and_default() {
    let t = Tree::new(
        "literal",
        &[(
            "src/main.rs",
            "fn main() {\n    let h = std::env::var(\"APP_HOST\").unwrap_or(\"localhost\".into());\n}\n",
        )],
    );
    let p = scan(&t.0, &schema(), &mut std_env()).unwrap();
    assert!(!p.is_partial());
    assert_eq!(p.proposals.len(), 1);
    let one = &p.proposals[0];
    assert_eq!(
        (one.env.as_str(), one.key.as_str()),
        ("APP_HOST", "app.host")
    );
    assert_eq!(one.default_seen.as_deref(), Some("localhost"));
    assert_eq!(one.sites[0].line, 2);
}

#[test]
fn a_dynamic_name_is_reported_by_location_not_guessed() {
    let t = Tree::new(
        "dynamic",
        &[(
            "src/main.rs",
            "fn f(n: &str) {\n    let _ = std::env::var(n);\n}\n",
        )],
    );
    let p = scan(&t.0, &schema(), &mut std_env()).unwrap();
    assert!(p.proposals.is_empty());
    assert_eq!(p.dynamic.len(), 1);
    assert_eq!(p.dynamic[0].line, 2);
}

#[test]
fn a_secret_name_never_carries_the_default_seen_beside_it() {
    let t = Tree::new(
        "secret",
        &[(
            "src/main.rs",
            "fn f() {\n    let _ = std::env::var(\"DB_PASSWORD\").unwrap_or(\"hunter2-canary\".into());\n}\n",
        )],
    );
    let p = scan(&t.0, &schema(), &mut std_env()).unwrap();
    assert_eq!(p.proposals.len(), 1);
    assert!(p.proposals[0].secret && p.proposals[0].default_seen.is_none());
    let nv = p.proposals[0].to_new_value();
    let text = add_value(SCHEMA, &nv).unwrap();
    let leaked = [format!("{p:?}"), format!("{nv:?}"), text.clone()]
        .iter()
        .any(|shown| shown.contains("hunter2-canary"));
    assert!(!leaked);
    let s = Schema::parse(&text).unwrap();
    let d = s.get("db.password").unwrap();
    assert!(d.secret && d.default.is_none() && d.flag.is_none());
}

#[test]
fn a_variable_the_schema_declares_is_not_proposed() {
    let t = Tree::new(
        "known",
        &[(
            "src/main.rs",
            "fn f() { let _ = std::env::var(\"T_PORT\"); }\n",
        )],
    );
    let p = scan(&t.0, &schema(), &mut std_env()).unwrap();
    assert!(p.proposals.is_empty());
    assert_eq!(p.known, 1);
}

#[test]
fn a_key_clash_with_another_env_is_listed_for_a_human() {
    // SERVER_PORT would be guessed as server.port, which the schema gives to T_PORT.
    let t = Tree::new(
        "clash",
        &[(
            "src/main.rs",
            "fn f() { let _ = std::env::var(\"SERVER_PORT\"); }\n",
        )],
    );
    let p = scan(&t.0, &schema(), &mut std_env()).unwrap();
    assert!(p.proposals.is_empty());
    assert_eq!(p.conflicts, vec!["SERVER_PORT".to_owned()]);
}

#[test]
fn a_function_of_the_projects_own_is_rejected_not_proposed() {
    let t = Tree::new(
        "own",
        &[("src/main.rs", "fn f() { let _ = env::var(\"X_Y\"); }\n")],
    );
    let mut own = Fixed(Ok(Some("/work/proj/src/env.rs".into())));
    let p = scan(&t.0, &schema(), &mut own).unwrap();
    assert!(p.proposals.is_empty());
    assert_eq!(p.rejected, 1);
    assert!(!p.is_partial());
}

#[test]
fn a_call_the_server_cannot_resolve_makes_the_scan_partial() {
    let t = Tree::new(
        "unresolved",
        &[(
            "src/main.rs",
            "fn f() { let _ = std::env::var(\"X_Y\"); }\n",
        )],
    );
    let p = scan(&t.0, &schema(), &mut Fixed(Ok(None))).unwrap();
    assert!(p.proposals.is_empty());
    assert_eq!(p.unresolved, 1);
    assert!(p.is_partial(), "an empty list must not look complete");
}

#[test]
fn a_server_error_stops_the_scan_naming_the_server() {
    let t = Tree::new(
        "dead",
        &[(
            "src/main.rs",
            "fn f() { let _ = std::env::var(\"X_Y\"); }\n",
        )],
    );
    let dead = ScanError::Server {
        command: "rust-analyzer".into(),
        reason: "exited".into(),
    };
    let e = scan(&t.0, &schema(), &mut Fixed(Err(dead))).unwrap_err();
    assert!(e.to_string().contains("rust-analyzer"));
}

#[test]
fn macros_are_read_without_the_server_and_option_env_is_not_counted_twice() {
    let t = Tree::new(
        "macros",
        &[(
            "src/main.rs",
            "const A: &str = env!(\"BUILD_ID\");\nconst B: Option<&str> = option_env!(\"BUILD_REV\");\n",
        )],
    );
    // A resolver that would reject everything proves the macros never reach it.
    let mut reject = Fixed(Ok(Some("/elsewhere.rs".into())));
    let p = scan(&t.0, &schema(), &mut reject).unwrap();
    assert_eq!(p.candidates, 2);
    let envs: Vec<_> = p.proposals.iter().map(|x| x.env.as_str()).collect();
    assert_eq!(envs, ["BUILD_ID", "BUILD_REV"]);
}

#[test]
fn a_commented_out_read_is_ignored() {
    let t = Tree::new(
        "comment",
        &[(
            "src/main.rs",
            "// let _ = std::env::var(\"OLD_ONE\");\nfn f() {}\n",
        )],
    );
    let p = scan(&t.0, &schema(), &mut std_env()).unwrap();
    assert_eq!(p.candidates, 0);
}

#[test]
fn integer_and_bool_defaults_become_typed_values() {
    let t = Tree::new(
        "typed",
        &[(
            "src/main.rs",
            "fn f() {\n let _ = std::env::var(\"JOB_RETRIES\").ok().unwrap_or(3);\n let _ = std::env::var(\"JOB_VERBOSE\").unwrap_or(false);\n}\n",
        )],
    );
    let p = scan(&t.0, &schema(), &mut std_env()).unwrap();
    let mut text = SCHEMA.to_owned();
    for pr in &p.proposals {
        text = add_value(&text, &pr.to_new_value()).unwrap();
    }
    let s = Schema::parse(&text).unwrap();
    assert_eq!(s.get("job.retries").unwrap().ty.name(), "int");
    assert_eq!(s.get("job.verbose").unwrap().ty.name(), "bool");
}

#[test]
fn a_target_directory_and_dot_directories_are_not_scanned() {
    let t = Tree::new(
        "skip",
        &[
            (
                "target/debug/x.rs",
                "fn f() { let _ = std::env::var(\"IN_TARGET\"); }\n",
            ),
            (
                ".git/y.rs",
                "fn f() { let _ = std::env::var(\"IN_GIT\"); }\n",
            ),
            ("src/main.rs", "fn main() {}\n"),
        ],
    );
    let p = scan(&t.0, &schema(), &mut std_env()).unwrap();
    assert_eq!((p.files, p.candidates), (1, 0));
}

#[test]
fn accepting_an_unknown_variable_names_what_was_proposed() {
    let t = Tree::new(
        "accept-unknown",
        &[(
            "src/main.rs",
            "fn f() { let _ = std::env::var(\"APP_HOST\"); }\n",
        )],
    );
    let p = scan(&t.0, &schema(), &mut std_env()).unwrap();
    let err = p.accept(SCHEMA, &["APP_HOTS".to_owned()]).unwrap_err();
    let shown = err.to_string();
    assert!(shown.contains("APP_HOTS") && shown.contains("APP_HOST"));
}

#[test]
fn accepting_adds_only_what_was_named() {
    let t = Tree::new(
        "accept-some",
        &[(
            "src/main.rs",
            "fn f() { let _ = std::env::var(\"APP_HOST\"); let _ = std::env::var(\"APP_MODE\"); }\n",
        )],
    );
    let p = scan(&t.0, &schema(), &mut std_env()).unwrap();
    let out = p.accept(SCHEMA, &["APP_MODE".to_owned()]).unwrap();
    let s = Schema::parse(&out).unwrap();
    assert!(s.get("app.mode").is_some() && s.get("app.host").is_none());
}

#[test]
fn the_report_names_partial_and_never_carries_a_secret_default() {
    let t = Tree::new(
        "report",
        &[(
            "src/main.rs",
            "fn f() {\n let _ = std::env::var(\"DB_PASSWORD\").unwrap_or(\"hunter2-canary\".into());\n let _ = std::env::var(\"LOST_ONE\");\n}\n",
        )],
    );
    // Resolve the first call, fail the second: one proposal and a partial result.
    struct Alternate(bool);
    impl Resolver for Alternate {
        fn definition(
            &mut self,
            _: &Path,
            _: &str,
            _: u32,
            _: u32,
        ) -> Result<Option<String>, ScanError> {
            self.0 = !self.0;
            Ok(self.0.then(|| STD_ENV.to_owned()))
        }
    }
    let p = scan(&t.0, &schema(), &mut Alternate(false)).unwrap();
    let r = p.report();
    assert!(r.contains("PARTIAL"));
    assert!(r.contains("DB_PASSWORD") && r.contains("(no default)"));
    assert!(!r.contains("hunter2-canary"));
}

#[test]
fn the_report_says_where_the_unresolved_calls_are() {
    let t = Tree::new(
        "where",
        &[(
            "src/main.rs",
            "fn f() {
 let _ = std::env::var(\"X_Y\");

 let _ = std::env::var(\"Z_W\");
}
",
        )],
    );
    let p = scan(&t.0, &schema(), &mut Fixed(Ok(None))).unwrap();
    let r = p.report();
    let line = r.lines().find(|l| l.starts_with("PARTIAL")).unwrap();
    assert!(line.contains("src/main.rs:2, src/main.rs:4"), "{line}");
}

const PY_OS: &str = "/x/pyright/dist/typeshed-fallback/stdlib/os/__init__.pyi";
const NODE_PROCESS: &str = "/x/node_modules/@types/node/process.d.ts";

fn at(path: &str) -> Fixed {
    Fixed(Ok(Some(path.to_owned())))
}

fn envs(p: &configurant_scan::Proposals) -> Vec<&str> {
    p.proposals.iter().map(|x| x.env.as_str()).collect()
}

/// A stand-in for a secret default, joined here so no scanner reads the source below as holding a credential.
const PY_CANARY: &str = concat!("hunter2", "-canary");

fn py() -> String {
    PY.replace("{CANARY}", PY_CANARY)
}

const PY: &str = r#"import os
a = os.getenv("PY_HOST", 'localhost')
b = os.environ.get("PY_TOKEN", "{CANARY}")
c = os.environ["PY_PORT"]
os.environ["PY_WRITTEN"] = "1"
d = os.getenv(f"PY_{a}")
e = os.getenv("PY_" + a)
# os.getenv("PY_COMMENTED")
"#;

#[test]
fn python_reads_are_found_writes_and_comments_are_not() {
    let t = Tree::new(
        "py",
        &[
            ("app.py", py().as_str()),
            ("venv/lib.py", "os.getenv('PY_VENDORED')\n"),
        ],
    );
    let p = scan_lang(&t.0, &schema(), &mut at(PY_OS), Language::Python).unwrap();
    assert_eq!(envs(&p), ["PY_HOST", "PY_PORT", "PY_TOKEN"]);
    assert_eq!(p.dynamic.len(), 2);
    assert_eq!(p.proposals[0].default_seen.as_deref(), Some("localhost"));
    assert!(!p.is_partial());
}

#[test]
fn a_python_secret_default_reaches_no_output() {
    let t = Tree::new("pysecret", &[("app.py", py().as_str())]);
    let p = scan_lang(&t.0, &schema(), &mut at(PY_OS), Language::Python).unwrap();
    let text = p.accept(SCHEMA, &["PY_TOKEN".to_owned()]).unwrap();
    let leaked = [format!("{p:?}"), p.report(), text]
        .iter()
        .any(|o| o.contains(PY_CANARY));
    assert!(!leaked);
}

#[test]
fn a_python_look_alike_is_rejected() {
    let t = Tree::new("pyown", &[("app.py", "config.getenv('NOT_ENV')\n")]);
    let p = scan_lang(&t.0, &schema(), &mut at("/p/config.py"), Language::Python).unwrap();
    assert_eq!((p.proposals.len(), p.rejected), (0, 1));
}

const TS: &str = r#"const a = process.env.TS_HOST ?? "localhost";
const b = process.env["TS_PORT"] || 8080;
process.env.TS_WRITTEN = "1";
const c = process.env[a];
const { TS_X } = process.env;
// process.env.TS_COMMENTED
if (process.env.TS_FLAG === "1") {}
"#;

#[test]
fn typescript_reads_are_found_and_computed_ones_reported() {
    let t = Tree::new(
        "ts",
        &[
            ("src/a.ts", TS),
            ("node_modules/x/a.js", "process.env.TS_VENDORED\n"),
        ],
    );
    let p = scan_lang(&t.0, &schema(), &mut at(NODE_PROCESS), Language::TypeScript).unwrap();
    assert_eq!(envs(&p), ["TS_FLAG", "TS_HOST", "TS_PORT"]);
    assert_eq!(p.dynamic.len(), 2);
    assert_eq!(p.proposals[1].default_seen.as_deref(), Some("localhost"));
    assert_eq!(p.proposals[2].default_seen.as_deref(), Some("8080"));
}

#[test]
fn every_typescript_and_javascript_extension_is_scanned() {
    let t = Tree::new(
        "exts",
        &[
            ("src/a.tsx", "process.env.FROM_TSX;\n"),
            ("src/b.jsx", "process.env.FROM_JSX;\n"),
            ("src/c.mts", "process.env.FROM_MTS;\n"),
            ("src/d.cts", "process.env.FROM_CTS;\n"),
            ("src/e.mjs", "process.env.FROM_MJS;\n"),
            ("src/f.cjs", "process.env.FROM_CJS;\n"),
        ],
    );
    let p = scan_lang(&t.0, &schema(), &mut at(NODE_PROCESS), Language::TypeScript).unwrap();
    let expected = [
        "FROM_CJS", "FROM_CTS", "FROM_JSX", "FROM_MJS", "FROM_MTS", "FROM_TSX",
    ];
    assert_eq!(envs(&p), expected);
    assert!(!p.is_partial());
}

#[test]
fn an_unknown_language_is_an_error_with_a_suggestion() {
    let e = "pyhton".parse::<Language>().unwrap_err().to_string();
    assert!(e.contains("did you mean `python`"));
}

#[test]
fn a_typescript_look_alike_is_rejected() {
    let t = Tree::new("tsown", &[("a.ts", "process.env.NOT_ENV;\n")]);
    let p = scan_lang(&t.0, &schema(), &mut at("/p/a.ts"), Language::TypeScript).unwrap();
    assert_eq!((p.proposals.len(), p.rejected), (0, 1));
}

#[test]
fn a_python_subscript_read_with_no_default_anywhere_is_required() {
    let t = Tree::new(
        "required",
        &[(
            "app.py",
            "import os
a = os.environ[\"APP_MUST\"]
b = os.environ.get(\"APP_MAY\")
c = os.environ[\"APP_HAS\"]
d = os.getenv(\"APP_HAS\", \"x\")
e = os.environ[\"APP_TOKEN\"]
f = os.getenv(\"APP_TOKEN\", \"canary\")
",
        )],
    );
    let mut py = Fixed(Ok(Some(PY_OS.into())));
    let p = scan_lang(&t.0, &schema(), &mut py, Language::Python).unwrap();
    let required: Vec<_> = p
        .proposals
        .iter()
        .filter(|p| p.required)
        .map(|p| p.env.as_str())
        .collect();
    assert_eq!(required, ["APP_MUST"]);
    assert!(
        p.report()
            .lines()
            .any(|l| l.contains("APP_MUST") && l.contains("(required)"))
    );
    let out = p.accept(SCHEMA, &["APP_MUST".to_owned()]).unwrap();
    let s = Schema::parse(&out).unwrap();
    assert!(s.get("app.must").unwrap().required);
}
