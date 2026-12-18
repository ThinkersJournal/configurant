// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mutation pass 2026-12-18, `src/json_schema.rs` (`docs/MUTATION.md`): the printer's layout. The other tests read the text back with a
//! parser, which cannot see a wrong indent or an empty list split over two lines; these check the text itself.

use configurant::Schema;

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
min = 1
max = 65535
description = "listen port"

[[value]]
key = "server.mode"
type = "enum"
choices = ["fast", "safe"]
default = "safe"
description = "how it runs"

[[value]]
key = "tags"
type = "list"
default = []
description = "labels"
"#;

#[test]
fn every_line_is_indented_two_spaces_per_open_level() {
    let text = Schema::parse(SCHEMA).unwrap().json_schema();
    let mut depth = 0usize;
    for line in text.lines() {
        let trimmed = line.trim_start();
        let closes = trimmed.starts_with('}') || trimmed.starts_with(']');
        if closes {
            depth -= 1;
        }
        let spaces = line.len() - trimmed.len();
        assert_eq!(spaces, depth * 2, "a line is indented to its depth");
        let opens = trimmed.ends_with('{') || trimmed.ends_with('[');
        if opens {
            depth += 1;
        }
    }
    assert_eq!(depth, 0, "every level closed");
}

#[test]
fn an_empty_list_is_written_on_one_line() {
    let text = Schema::parse(SCHEMA).unwrap().json_schema();
    assert!(
        text.contains("\"default\": []"),
        "the empty default is `[]`"
    );
    assert!(
        text.contains("\"enum\": [\n"),
        "a list with items is spread out"
    );
}

const TYPES: &str = r#"
[project]
name = "demo"
version = "0.1.0"
summary = "a demo"
schema_version = 1

[[value]]
key = "flag"
type = "bool"
default = true
description = "a\u0001 b"

[[value]]
key = "name"
type = "string"
default = "x"
description = "a name"

[[value]]
key = "ratio"
type = "float"
default = 0.5
description = "a ratio"

[[value]]
key = "tags"
type = "list"
default = ["a", "b"]
description = "labels"

[[table]]
key = "mount"
description = "mounts"

[[table.field]]
key = "path"
type = "path"
required = true
description = "where"

[[map]]
key = "job.env"
value_type = "string"
description = "environment for the job"
"#;

#[test]
fn every_type_and_default_is_exported_and_a_control_character_is_escaped() {
    let text = Schema::parse(TYPES).unwrap().json_schema();
    assert!(
        text.contains("\"description\": \"a\\u0001 b\""),
        "a control character is escaped and a space is not"
    );
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    let p = &v["properties"];
    assert_eq!(p["flag"]["type"], "boolean");
    assert_eq!(p["flag"]["default"], true);
    assert_eq!(p["name"]["default"], "x");
    assert_eq!(p["ratio"]["type"], "number");
    assert_eq!(p["ratio"]["default"], 0.5);
    assert_eq!(p["tags"]["default"], serde_json::json!(["a", "b"]));
    assert_eq!(p["mount"]["type"], "array");
    assert_eq!(p["job"]["properties"]["env"]["type"], "object");
}

#[test]
fn a_table_with_no_fields_has_an_empty_properties_object_on_one_line() {
    let text = Schema::parse(
        r#"
[project]
name = "demo"
version = "0.1.0"
summary = "a demo"
schema_version = 1

[[table]]
key = "empty"
description = "no fields"
"#,
    )
    .unwrap()
    .json_schema();
    assert!(
        text.contains("\"properties\": {}"),
        "an empty object is `{{}}`"
    );
}
