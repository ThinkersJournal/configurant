// SPDX-License-Identifier: MIT OR Apache-2.0
//! Known-bad (ROADMAP 43): which language server command the binary really starts. A fake server records
//! its arguments and exits, so the scan fails; only what was started is checked.

use std::path::{Path, PathBuf};
use std::process::Command;

/// A directory holding a project and a fake server called `name` (a `.cmd` shim on Windows, as npm makes).
fn setup(case: &str, name: &str) -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("configurant-scan-{case}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("configurant.toml"),
        "project = { name = \"a\", version = \"1\", summary = \"s\", schema_version = 1 }\n",
    )
    .unwrap();
    let server = if cfg!(windows) {
        let p = dir.join(format!("{name}.cmd"));
        std::fs::write(&p, "@echo off\r\necho started %*> \"%~dp0started.txt\"\r\n").unwrap();
        p
    } else {
        let p = dir.join(name);
        std::fs::write(
            &p,
            "#!/bin/sh\necho \"started $*\" > \"${0%/*}/started.txt\"\n",
        )
        .unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        p
    };
    (dir, server)
}

/// Run a Python scan with `args` and `PATH` set to the fake's directory first; what the fake was given.
fn started(dir: &Path, args: &[&str]) -> String {
    started_in(dir, "python", args)
}

fn started_in(dir: &Path, lang: &str, args: &[&str]) -> String {
    let path = std::env::join_paths(std::iter::once(dir.to_path_buf()).chain(
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()),
    ))
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_configurant-scan"))
        .arg(dir.join("configurant.toml"))
        .arg("--root")
        .arg(dir)
        .args(["--lang", lang, "--wait", "5"])
        .args(args)
        .env("PATH", path)
        .output()
        .unwrap();
    assert!(!out.status.success(), "a fake server cannot answer");
    let text = std::fs::read_to_string(dir.join("started.txt")).unwrap_or_default();
    text.trim().to_owned()
}

#[test]
fn naming_the_default_server_by_path_keeps_its_stdio_argument() {
    let (dir, server) = setup("by-path", "pyright-langserver");
    let got = started(&dir, &["--server", server.to_str().unwrap()]);
    assert_eq!(got, "started --stdio");
}

#[test]
fn the_default_server_name_finds_the_shim_on_path() {
    let (dir, _) = setup("on-path", "pyright-langserver");
    assert_eq!(started(&dir, &[]), "started --stdio");
}

#[test]
fn given_arguments_replace_the_default_and_another_server_gets_none() {
    let (dir, server) = setup("own-args", "pyright-langserver");
    let server = server.to_str().unwrap();
    let got = started(&dir, &["--server", server, "--server-arg=--other"]);
    assert_eq!(got, "started --other");
    let (dir, server) = setup("wrapper", "my-wrapper");
    let got = started(&dir, &["--server", server.to_str().unwrap()]);
    assert_eq!(got, "started");
}

#[test]
fn the_typescript_default_server_is_its_own_with_its_own_stdio_argument() {
    // Mutation pass 2026-12-17: the TypeScript arm survived being deleted (it fell to rust-analyzer).
    let (dir, _) = setup("ts-default", "typescript-language-server");
    assert_eq!(started_in(&dir, "typescript", &[]), "started --stdio");
}
