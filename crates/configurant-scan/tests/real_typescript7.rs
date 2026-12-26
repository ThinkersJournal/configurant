// SPDX-License-Identifier: MIT OR Apache-2.0
//! One scan against TypeScript 7's own language server, `tsc --lsp -stdio` (the native binary of the
//! `@typescript/typescript-<os>-<arch>` package). It needs the pinned packages of `tests/node7`
//! (`npm ci --ignore-scripts` there); when they are missing this fails, it does not skip.

use std::path::{Path, PathBuf};
use std::time::Duration;

use configurant::Schema;
use configurant_scan::lsp::LspResolver;
use configurant_scan::{Language, scan_lang};

const SCHEMA: &str = r#"
[project]
name = "t"
version = "1.0.0"
schema_version = 1
"#;

fn modules() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/node7/node_modules")
}

/// The native `tsc` of this platform's package.
fn native_tsc() -> PathBuf {
    let os = if cfg!(windows) {
        "win32"
    } else if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    };
    let arch = if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "x64"
    };
    let exe = if cfg!(windows) { "tsc.exe" } else { "tsc" };
    modules()
        .join("@typescript")
        .join(format!("typescript-{os}-{arch}"))
        .join("lib")
        .join(exe)
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).expect("run `npm ci --ignore-scripts` in tests/node7") {
        let e = e.unwrap();
        let target = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy(&e.path(), &target);
        } else {
            std::fs::copy(e.path(), target).unwrap();
        }
    }
}

fn project(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cfg-scan-ts7-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("a.ts"),
        "const a = process.env.REAL_HOST ?? \"localhost\";\n\
         const b = process.env[\"REAL_TOKEN\"];\n\
         function f(process: { env: Record<string, string> }) { return process.env.OWN_THING; }\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("tsconfig.json"),
        "{\"compilerOptions\":{\"types\":[\"node\"]},\"include\":[\"*.ts\"]}\n",
    )
    .unwrap();
    for package in ["@types/node", "undici-types"] {
        copy(
            &modules().join(package),
            &dir.join("node_modules").join(package),
        );
    }
    dir
}

/// The server is TypeScript 7's own: the scan confirms `process.env` against `@types/node` and rejects a
/// look-alike, as with TypeScript 5.
#[test]
fn typescript_7_confirms_process_env_and_rejects_a_look_alike() {
    let dir = project("env");
    let tsc = native_tsc();
    assert!(
        tsc.is_file(),
        "run `npm ci --ignore-scripts` in tests/node7"
    );
    let args = ["--lsp".to_owned(), "-stdio".to_owned()];
    let mut ls = LspResolver::start(
        &tsc.to_string_lossy(),
        &args,
        &dir,
        Duration::from_secs(180),
    )
    .expect("the language server must start");
    let p = scan_lang(
        &dir,
        &Schema::parse(SCHEMA).unwrap(),
        &mut ls,
        Language::TypeScript,
    )
    .unwrap();
    drop(ls);
    let _ = std::fs::remove_dir_all(&dir);
    let (unresolved, found, refused) = (p.unresolved, p.proposals.len(), p.rejected);
    assert!(
        !p.is_partial() && found == 2 && refused == 1,
        "unresolved={unresolved} proposals={found} rejected={refused} (expected 0, 2, 1)"
    );
    let envs: Vec<_> = p.proposals.iter().map(|x| x.env.as_str()).collect();
    assert_eq!(envs, ["REAL_HOST", "REAL_TOKEN"]);
    assert_eq!(p.proposals[0].default_seen.as_deref(), Some("localhost"));
    assert!(p.proposals[1].secret);
}

/// Known-bad: a server path that does not exist is a start error naming that command.
#[test]
fn a_missing_typescript_7_server_is_a_start_error_naming_it() {
    let dir = project("missing");
    let missing = dir.join("no-such-tsc");
    let args = ["--lsp".to_owned(), "-stdio".to_owned()];
    let started = LspResolver::start(
        &missing.to_string_lossy(),
        &args,
        &dir,
        Duration::from_secs(30),
    );
    let _ = std::fs::remove_dir_all(&dir);
    match started {
        Err(configurant_scan::ScanError::Server { command, .. }) => {
            assert!(command.ends_with("no-such-tsc"), "the command is named");
        }
        _ => panic!("a missing server must be a start error"),
    }
}

/// The documented command line: `--server <tsc> --server-arg=--lsp --server-arg=-stdio` scans on TypeScript 7.
#[test]
fn the_documented_command_line_scans_on_typescript_7() {
    let dir = project("cli");
    std::fs::write(dir.join("configurant.toml"), SCHEMA).unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_configurant-scan"))
        .arg(dir.join("configurant.toml"))
        .arg("--root")
        .arg(&dir)
        .args(["--lang", "typescript", "--wait", "180", "--server"])
        .arg(native_tsc())
        .args(["--server-arg=--lsp", "--server-arg=-stdio"])
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let shown = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(out.status.code(), Some(0), "the scan completes");
    assert!(
        shown.contains("REAL_HOST") && shown.contains("REAL_TOKEN"),
        "both reads are proposed"
    );
    assert!(!shown.contains("OWN_THING"), "the look-alike is not");
}
