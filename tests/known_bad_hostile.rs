// SPDX-License-Identifier: MIT OR Apache-2.0
//! ROADMAP row 39: malformed and hostile input is an error, never a panic or a stack overflow, and text past a size
//! bound is refused by name. A stack overflow aborts the whole test binary, so reaching the end is the assertion.

use configurant::{Loader, Mount, Schema};
use std::collections::BTreeMap;

const SCHEMA: &str = r#"
[project]
name = "demo"
version = "0.1.0"
summary = "s"
schema_version = 1
env_prefix = "DEMO_"
config_version = 2

[[migration]]
from = 1
to = 2
ops = [{ op = "rename", from = "server.old", to = "server.port" }]

[[value]]
key = "server.port"
type = "int"
default = 8080
min = 1
max = 65535
env = "DEMO_PORT"
description = "d"
flag = "--port"

[[value]]
key = "tags"
type = "list"
default = []
env = "DEMO_TAGS"
description = "d"

[[table]]
key = "peers"
description = "d"
field = [{ key = "name", type = "string", description = "d" }]

[[map]]
key = "labels"
value_type = "string"
description = "d"
"#;

const FILE: &str = "config_version = 2\ntags = [\"a\"]\n[server]\nport = 9\n[[peers]]\nname = \"x\"\n[labels]\na = \"b\"\n";

fn drive(schema_text: &str, file: &str) {
    let _ = Schema::parse(schema_text);
    let _ = Schema::parse_with(schema_text, &[Mount::new("lib", schema_text)]);
    let Ok(schema) = Schema::parse(SCHEMA) else {
        panic!("the seed schema must parse");
    };
    for text in [schema_text, file] {
        let _ = Loader::new(&schema).file("f.toml", text).build();
        let _ = schema.migrate(text, Some(1));
        let _ = schema.migrate(text, Some(u32::MAX));
        let _ = schema.migrate_back(text, 1);
        let _ = schema.migrate_mount_back(text, "lib", 1);
        let env: BTreeMap<String, String> = ["DEMO_PORT", "DEMO_TAGS"]
            .iter()
            .map(|k| (k.to_string(), text.to_string()))
            .collect();
        let _ = Loader::new(&schema).env(env).build();
        let _ = Loader::new(&schema)
            .cli(vec!["--port".into(), text.to_string()])
            .build();
        let _ = Loader::new(&schema).cli(vec![text.to_string()]).build();
    }
}

/// xorshift64: the same inputs on every run, so a failure reproduces.
fn next(state: &mut u64) -> usize {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state as usize
}

fn mutate(seed: &str, state: &mut u64) -> String {
    const PIECES: [&str; 20] = [
        "[",
        "]",
        "{",
        "}",
        "=",
        ".",
        "\"",
        "'",
        "\n",
        "#",
        "\\",
        ",",
        "\u{0}",
        "é",
        "\u{202e}",
        "-1",
        "0",
        "99999999999999999999",
        "config_version",
        "nan",
    ];
    let mut chars: Vec<char> = seed.chars().collect();
    for _ in 0..1 + next(state) % 8 {
        let at = next(state) % (chars.len() + 1);
        match next(state) % 4 {
            0 => {
                let piece = PIECES[next(state) % PIECES.len()];
                chars.splice(at..at, piece.chars());
            }
            1 => {
                let end = (at + 1 + next(state) % 40).min(chars.len());
                chars.drain(at.min(end)..end);
            }
            2 => {
                let end = (at + 1 + next(state) % 80).min(chars.len());
                let copy: Vec<char> = chars[at.min(end)..end].to_vec();
                chars.splice(at..at, copy);
            }
            _ => chars.truncate(at),
        }
    }
    chars.into_iter().collect()
}

#[test]
fn mutated_input_never_panics() {
    let mut state = 0x9E37_79B9_7F4A_7C15;
    for _ in 0..1000 {
        let schema = mutate(SCHEMA, &mut state);
        let file = mutate(FILE, &mut state);
        drive(&schema, &file);
    }
}

#[test]
fn deep_nesting_never_overflows_the_stack() {
    let n = 20_000;
    for text in [
        format!("a = {}{}", "[".repeat(n), "]".repeat(n)),
        format!("a = {}1{}", "{b=".repeat(n), "}".repeat(n)),
        format!("{}a = 1", "a.".repeat(n)),
        format!("[{}a]\nx = 1", "a.".repeat(n)),
        format!("[labels]\n{}a = \"b\"", "a.".repeat(n)),
        "[".repeat(n),
    ] {
        drive(&text, &text);
    }
}

#[test]
fn text_past_the_size_bound_is_refused_by_name() {
    let big = "#".repeat(configurant::MAX_TEXT_BYTES + 1);
    let Ok(schema) = Schema::parse(SCHEMA) else {
        panic!("the seed schema must parse");
    };
    let said = |e: String| assert!(e.contains("larger than"));
    said(Schema::parse(&big).unwrap_err().to_string());
    said(
        Schema::parse_with(SCHEMA, &[Mount::new("lib", &big)])
            .unwrap_err()
            .to_string(),
    );
    said(
        Loader::new(&schema)
            .file("f.toml", &big)
            .build()
            .unwrap_err()
            .to_string(),
    );
    said(schema.migrate(&big, Some(1)).unwrap_err().to_string());
    said(schema.migrate_back(&big, 1).unwrap_err().to_string());
    // The editor reads an existing file through the same bound.
    said(
        configurant::edit::Session::new(&Loader::new(&schema).build().unwrap(), None)
            .review()
            .confirm()
            .file_text(&big)
            .unwrap_err()
            .to_string(),
    );
    // The bound itself is accepted.
    let at = "#".repeat(configurant::MAX_TEXT_BYTES);
    assert!(Loader::new(&schema).file("f.toml", &at).build().is_ok());
}
