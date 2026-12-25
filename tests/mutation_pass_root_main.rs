// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tests for the mutants of `src/main.rs` that the earlier tests did not catch (`docs/MUTATION.md`, PR 14):
//! the progress lines `configurant transfer` prints on stderr, and the `--mount NAME=FILE` check that refuses
//! an empty name or an empty file.

use std::process::{Command, Output};

fn run_cli(args: &[&str]) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_configurant"));
    cmd.args(args);
    cmd.env_clear();
    if let Some(root) = std::env::var_os("SystemRoot") {
        cmd.env("SystemRoot", root);
    }
    cmd.output().expect("the binary runs")
}

const SCHEMA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/configurant.toml");

/// A mount with an empty name, or with an empty file name, is refused as not `NAME=FILE` (it is not
/// mistaken for a file that cannot be read).
#[test]
fn a_mount_with_an_empty_name_or_an_empty_file_is_not_name_equals_file() {
    let dir = std::env::temp_dir().join(format!("configurant-mut-main-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("app.toml");
    let fragment = dir.join("webhost.toml");
    std::fs::write(&file, "port = 1\n").unwrap();
    std::fs::write(&fragment, "x = 1\n").unwrap();
    let (f, frag) = (file.to_str().unwrap(), fragment.to_str().unwrap());
    let no_name = format!("={frag}");
    for (case, mount) in [("empty name", no_name.as_str()), ("empty file", "webhost=")] {
        let o = run_cli(&["migrate", SCHEMA, f, "--from", "1", "--mount", mount]);
        let shown = format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        );
        assert_eq!(o.status.code(), Some(2), "{case}: exit code");
        assert!(
            shown.contains("NAME=FILE"),
            "{case}: the error says NAME=FILE"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// `transfer` says on stderr when it starts copying and when it starts checking the copy, once each.
#[cfg(feature = "persistant-blocking")]
#[test]
fn a_transfer_says_when_it_copies_and_when_it_checks_the_copy() {
    use configurant::persistant::Endpoint;
    use persistant::capability::provider::ProviderNeeds;
    use persistant::kv::KvBackend;
    use persistant::registry;

    let dir = std::env::temp_dir().join(format!("configurant-mut-main-tr-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("runtime")
        .block_on(async {
            let gate =
                ProviderNeeds::new(Vec::new(), configurant::persistant::Durability::Volatile);
            let h = registry::open_named("fs", &Endpoint::path(&dir), &gate)
                .await
                .expect("open fs");
            for i in 0..50u8 {
                h.kv()
                    .put(&format!("rec/{i:04}"), vec![i, 0, 255], None)
                    .await
                    .unwrap();
            }
        });
    let ep = format!("fs={}", dir.display());
    let o = run_cli(&[
        "transfer",
        "--from",
        "fs",
        "--to",
        "memory",
        "--min-durability",
        "volatile",
        "--endpoint",
        &ep,
    ]);
    let _ = std::fs::remove_dir_all(&dir);
    let err = String::from_utf8_lossy(&o.stderr).into_owned();
    assert!(o.status.success(), "the transfer succeeds");
    assert_eq!(err.matches("copying...").count(), 1, "one copying line");
    assert_eq!(
        err.matches("checking the copy...").count(),
        1,
        "one checking line"
    );
}
