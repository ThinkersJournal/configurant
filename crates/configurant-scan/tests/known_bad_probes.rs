// SPDX-License-Identifier: MIT OR Apache-2.0
//! Hardening probes for scan assist: hard-coded literals beside secret reads, hostile or odd servers and paths,
//! and `--accept` of a name nobody proposed. Assertions are on booleans so a failing assert never prints the canary.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use configurant::Schema;
use configurant_scan::lsp::LspResolver;
use configurant_scan::{Language, Resolver, ScanError, scan, scan_lang};

/// A stand-in for a hard-coded credential, joined so no scanner reads this file as holding one.
const CANARY: &str = concat!("sk-live", "-abc123canary");
const STD_ENV: &str = "/home/u/.rustup/toolchains/t/lib/rustlib/src/rust/library/std/src/env.rs";
const PY_OS: &str = "/x/pyright/dist/typeshed-fallback/stdlib/os/__init__.pyi";
const NODE_PROCESS: &str = "/x/node_modules/@types/node/process.d.ts";

const SCHEMA: &str = "[project]\nname = \"t\"\nversion = \"1.0.0\"\nschema_version = 1\n";

struct Fixed(Option<String>);

impl Resolver for Fixed {
    fn definition(
        &mut self,
        _: &Path,
        _: &str,
        _: u32,
        _: u32,
    ) -> Result<Option<String>, ScanError> {
        Ok(self.0.clone())
    }
}

struct Tree(PathBuf);

impl Tree {
    fn new(name: &str, files: &[(&str, &[u8])]) -> Tree {
        let dir = std::env::temp_dir().join(format!("cfg-probe-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (rel, bytes) in files {
            let p = dir.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, bytes).unwrap();
        }
        Tree(dir)
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn schema() -> Schema {
    Schema::parse(SCHEMA).unwrap()
}

#[test]
fn a_literal_default_beside_a_secret_name_reaches_no_output_in_any_language() {
    let py = format!(
        "import os\na = os.environ.get(\"API_TOKEN\", \"{CANARY}\")\nb = os.getenv('DB_PASSWORD', '{CANARY}')\n"
    );
    let ts = format!(
        "const a = process.env.API_TOKEN ?? \"{CANARY}\";\nconst b = process.env[\"CLIENT_SECRET\"] || \"{CANARY}\";\n"
    );
    let rs = format!(
        "fn f() {{\n let _ = std::env::var(\"API_TOKEN\").unwrap_or(\"{CANARY}\".into());\n}}\n"
    );
    for (lang, file, text, def) in [
        (Language::Python, "app.py", py, PY_OS),
        (Language::TypeScript, "a.ts", ts, NODE_PROCESS),
        (Language::Rust, "src/main.rs", rs, STD_ENV),
    ] {
        let t = Tree::new("secretdefault", &[(file, text.as_bytes())]);
        let p = scan_lang(&t.0, &schema(), &mut Fixed(Some(def.into())), lang).unwrap();
        assert!(!p.proposals.is_empty(), "{lang:?}: nothing proposed");
        let envs: Vec<String> = p.proposals.iter().map(|x| x.env.clone()).collect();
        let mut shown = vec![format!("{p:?}"), p.report()];
        for pr in &p.proposals {
            assert!(
                pr.secret && pr.default_seen.is_none(),
                "{lang:?} {}",
                pr.env
            );
            shown.push(format!("{:?}", pr.to_new_value()));
        }
        // What `--accept` prints, and what `--accept --write` writes, are this same text.
        shown.push(p.accept(SCHEMA, &envs).unwrap());
        assert!(!shown.iter().any(|s| s.contains(CANARY)), "{lang:?} leaked");
    }
}

fn hostile_server(script: &str) -> (String, Vec<String>) {
    if cfg!(windows) {
        (
            "powershell".into(),
            vec!["-NoProfile".into(), "-Command".into(), script.into()],
        )
    } else {
        ("sh".into(), vec!["-c".into(), script.into()])
    }
}

#[test]
fn a_hostile_server_reply_is_an_error_or_no_answer_never_a_panic_and_never_source_text() {
    let t = Tree::new(
        "hostile",
        &[(
            "src/main.rs",
            format!("fn f() {{ let _ = std::env::var(\"X_Y\"); let _s = \"{CANARY}\"; }}\n")
                .as_bytes(),
        )],
    );
    let garbage = if cfg!(windows) {
        "[Console]::Out.Write(\"Content-Length: 12\r\n\r\n{not json at}\"); Start-Sleep 5"
    } else {
        "printf 'Content-Length: 12\\r\\n\\r\\n{not json at}'; sleep 5"
    };
    let (cmd, args) = hostile_server(garbage);
    let started = LspResolver::start(&cmd, &args, &t.0, Duration::from_secs(2));
    match started {
        Err(e) => assert!(!e.to_string().contains(CANARY)),
        Ok(mut server) => {
            let r = scan(&t.0, &schema(), &mut server);
            let shown = match r {
                Ok(p) => format!("{p:?} {}", p.report()),
                Err(e) => format!("{e} {e:?}"),
            };
            assert!(!shown.contains(CANARY));
        }
    }
}

#[test]
fn a_source_file_that_is_not_text_is_an_error_naming_the_path_not_the_bytes() {
    let mut bytes = format!("// {CANARY}\n").into_bytes();
    bytes.extend_from_slice(&[0xff, 0xfe, 0x00]);
    let t = Tree::new("binary", &[("src/main.rs", bytes.as_slice())]);
    let e = scan(&t.0, &schema(), &mut Fixed(Some(STD_ENV.into()))).unwrap_err();
    let shown = format!("{e} {e:?}");
    assert!(shown.contains("main.rs"), "names the file");
    assert!(!shown.contains(CANARY));
}

#[test]
fn a_root_and_file_name_with_spaces_and_unicode_scan_through_a_real_server_without_panic() {
    let fake = env!("CARGO_BIN_EXE_configurant-scan-fake-lsp");
    let long = "x".repeat(80);
    let rel = format!("src dir/\u{00fc}ber \u{4e2d}\u{6587} {long}.rs");
    let t = Tree::new(
        "uni \u{00e9}\u{1f512}",
        &[(
            rel.as_str(),
            format!("fn f() {{ let _ = std::env::var(\"APP_HOST\"); let _s = \"{CANARY}\"; }}\n")
                .as_bytes(),
        )],
    );
    let mut server = LspResolver::start(fake, &[], &t.0, Duration::from_secs(2)).unwrap();
    let p = scan(&t.0, &schema(), &mut server).unwrap();
    // The server knows nothing, so the read is unresolved and the scan says it is partial.
    assert!(p.is_partial() && p.unresolved == 1 && p.proposals.is_empty());
    let r = p.report();
    assert!(
        r.contains("\u{00fc}ber \u{4e2d}\u{6587}"),
        "path shown intact"
    );
    assert!(!format!("{p:?} {r}").contains(CANARY));
}

fn scan_bin(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_configurant-scan"))
        .args(args)
        .output()
        .unwrap();
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// A project whose only reads are macros (`env!`), which need no server answer to be proposed.
fn accept_fixture(name: &str) -> (Tree, PathBuf) {
    let t = Tree::new(
        name,
        &[(
            "src/main.rs",
            b"const A: &str = env!(\"APP_HOST\");\nconst B: &str = env!(\"APP_MODE\");\n",
        )],
    );
    let schema = t.0.join("configurant.toml");
    std::fs::write(&schema, SCHEMA).unwrap();
    (t, schema)
}

fn run_accept(t: &Tree, schema: &Path, extra: &[&str]) -> (i32, String, String) {
    let fake = env!("CARGO_BIN_EXE_configurant-scan-fake-lsp");
    let mut args = vec![
        schema.to_str().unwrap(),
        "--root",
        t.0.to_str().unwrap(),
        "--server",
        fake,
        "--wait",
        "3",
    ];
    args.extend_from_slice(extra);
    scan_bin(&args)
}

#[test]
fn accepting_an_unknown_name_fails_with_the_proposed_names_and_writes_nothing() {
    let (t, schema) = accept_fixture("accept-cli");
    // Sanity: the same fixture proposes both names, so the failure below is about the name.
    let (code, out, _) = run_accept(&t, &schema, &[]);
    assert!(code == 0 && out.contains("APP_HOST") && out.contains("APP_MODE"));

    let (code, out, err) = run_accept(
        &t,
        &schema,
        &["--accept", "APP_MODE", "--accept", "APP_HOTS", "--write"],
    );
    assert_eq!(code, 1);
    assert!(out.is_empty(), "nothing printed to stdout");
    assert!(
        err.contains("APP_HOTS") && err.contains("APP_HOST"),
        "{err}"
    );
    assert_eq!(
        std::fs::read_to_string(&schema).unwrap(),
        SCHEMA,
        "schema untouched"
    );
    assert!(!t.0.join("configurant.toml.bak").exists(), "no backup made");
}
#[test]
fn accepting_when_nothing_is_proposed_says_so_instead_of_an_empty_list() {
    let t = Tree::new("accept-none", &[("src/main.rs", b"fn main() {}\n")]);
    let p = scan(&t.0, &schema(), &mut Fixed(Some(STD_ENV.into()))).unwrap();
    let e = p
        .accept(SCHEMA, &["APP_HOST".to_owned()])
        .unwrap_err()
        .to_string();
    assert!(e.contains("APP_HOST"));
    assert!(
        !e.trim_end().ends_with(':') && !e.trim_end().ends_with("proposed;"),
        "an empty list of names reads as a suggestion with nothing in it: {e:?}"
    );
    assert!(e.contains("none") || e.contains("nothing"), "{e:?}");
}
