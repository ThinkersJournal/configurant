// SPDX-License-Identifier: MIT OR Apache-2.0
//! The README's statement about what the terminal program does with a schema or a file it cannot read, pinned by a test.

use std::process::Command;

const README: &str = include_str!("../README.md");

#[test]
fn a_schema_that_does_not_parse_or_a_file_that_cannot_be_read_is_one_line_and_exit_2() {
    let dir = std::env::temp_dir().join(format!("cfg-tui-readme-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a temp dir");
    let bad = dir.join("bad.toml");
    std::fs::write(&bad, "not [valid").expect("the bad schema is written");
    let missing = dir.join("no-such-schema.toml");
    for schema in [&bad, &missing] {
        let out = Command::new(env!("CARGO_BIN_EXE_configurant-tui"))
            .arg(schema)
            .arg("--file")
            .arg(dir.join("out.toml"))
            .output()
            .expect("the binary runs");
        assert_eq!(out.status.code(), Some(2), "exit code 2");
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(err.trim_end().lines().count(), 1, "one line on stderr");
    }
    assert!(
        README.contains(
            "A schema that does not parse or a file that cannot be read prints one line and exits with code 2."
        ),
        "the README says so"
    );
}
