// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mutation pass 2026-12-17 (`docs/MUTATION.md`): the Python and TypeScript readers' text rules. The language server is
//! replaced by one that always answers "the real environment API", so these check only what the reader makes of the text.

use std::path::{Path, PathBuf};

use configurant::Schema;
use configurant_scan::{Language, Proposals, Resolver, ScanError, scan_lang};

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
description = "listen port"
"#;

struct Always(&'static str);

impl Resolver for Always {
    fn definition(
        &mut self,
        _file: &Path,
        _text: &str,
        _line: u32,
        _col: u32,
    ) -> Result<Option<String>, ScanError> {
        Ok(Some(self.0.to_owned()))
    }
}

fn scan_source(
    name: &str,
    file: &str,
    source: &str,
    lang: Language,
    env_api: &'static str,
) -> Proposals {
    let root: PathBuf =
        std::env::temp_dir().join(format!("cfg-scan-lang-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join(file), source).unwrap();
    let schema = Schema::parse(SCHEMA).unwrap();
    let out = scan_lang(&root, &schema, &mut Always(env_api), lang);
    let _ = std::fs::remove_dir_all(&root);
    out.unwrap()
}

fn seen(p: &Proposals) -> Vec<(String, Option<String>)> {
    p.proposals
        .iter()
        .map(|p| (p.env.clone(), p.default_seen.clone()))
        .collect()
}

fn pair(env: &str, default: Option<&str>) -> (String, Option<String>) {
    (env.to_owned(), default.map(str::to_owned))
}

#[test]
fn python_reads_give_their_names_and_literal_defaults_and_skip_what_is_not_a_read() {
    let source = "import os\n\
a = os.getenv(\"P_TRUE\", True)\n\
b = os.getenv(\"P_FALSE\", False)\n\
c = os.getenv(\"P_INT\", 5)\n\
d = os.getenv(\"P_NONE\")\n\
e = os.environ.get('P_SQ', 'x')\n\
f = os.environ[\"P_IDX\"]\n\
g = os.getenv(\"\")\n\
h = os.getenv(\"P\\\\BS\")\n\
i = os.getenv(\"P_NL\nX\")\n\
j = os.getenv(name)\n\
# os.getenv(\"P_COMMENT\")\n\
k = xgetenv(\"P_GLUED\")\n";
    let p = scan_source(
        "py",
        "m.py",
        source,
        Language::Python,
        "/x/stdlib/os/__init__.pyi",
    );
    assert_eq!(p.language, Language::Python);
    assert_eq!(
        seen(&p),
        [
            pair("P_FALSE", Some("false")),
            pair("P_IDX", None),
            pair("P_INT", Some("5")),
            pair("P_NONE", None),
            pair("P_SQ", Some("x")),
            pair("P_TRUE", Some("true")),
        ]
    );
    // The empty name, the escaped name, the name over a line break and the computed name are computed reads.
    assert_eq!(p.dynamic.len(), 4);
}

#[test]
fn typescript_reads_give_their_names_and_defaults_and_skip_writes_and_look_alikes() {
    let source = "const a = process.env.T_ONE ?? \"x\";\n\
const b = process.env[\"T_TWO\"] || true;\n\
const c = process.env.T_THREE = \"w\";\n\
const d = process.environment.T_X;\n\
const e = myprocess.env.T_GLUED;\n\
const f = process.env;\n\
// process.env.T_COMMENT\n";
    let p = scan_source(
        "ts",
        "m.ts",
        source,
        Language::TypeScript,
        "/n/@types/node/process.d.ts",
    );
    assert_eq!(p.language, Language::TypeScript);
    assert_eq!(
        seen(&p),
        [pair("T_ONE", Some("x")), pair("T_TWO", Some("true"))]
    );
    assert_eq!(p.dynamic.len(), 1, "only the whole-object read is computed");
}

/// Records every position the server is asked about.
struct Recording(Vec<(u32, u32)>);

impl Resolver for Recording {
    fn definition(
        &mut self,
        _file: &Path,
        _text: &str,
        line: u32,
        col: u32,
    ) -> Result<Option<String>, ScanError> {
        self.0.push((line, col));
        Ok(None)
    }
}

fn positions(file: &str, source: &str, lang: Language) -> Vec<(u32, u32)> {
    let root: PathBuf =
        std::env::temp_dir().join(format!("cfg-scan-pos-{file}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join(file), source).unwrap();
    let schema = Schema::parse(SCHEMA).unwrap();
    let mut rec = Recording(Vec::new());
    let _ = scan_lang(&root, &schema, &mut rec, lang);
    let _ = std::fs::remove_dir_all(&root);
    rec.0
}

#[test]
fn the_server_is_asked_about_the_exact_line_and_column_of_the_identifier() {
    // Mutation pass 2026-12-17: the offset of each line start survived `+ 1` becoming `- 1` and `* 1`.
    let py = "import os\n\nx = 1\na = os.getenv(\"A\")\n  b = os.environ.get(\"B\")\n";
    // The call's name starts at column 7 of line 3 and column 9 of line 4 (both 0-based).
    assert_eq!(positions("m.py", py, Language::Python), [(3, 7), (4, 9)]);
    let ts = "const a = 1;\n\n  const b = process.env.B;\n";
    // The identifier is `env`, 8 characters into `process.env`.
    assert_eq!(positions("m.ts", ts, Language::TypeScript), [(2, 20)]);
}
