// SPDX-License-Identifier: MIT OR Apache-2.0
//! One scan each against a real pyright and a real typescript-language-server. They need `node` and the
//! pinned packages of `tests/node` (`npm ci --ignore-scripts` there); when those are missing this fails, it
//! does not skip.

use std::path::{Path, PathBuf};
use std::time::Duration;

use configurant::Schema;
use configurant_scan::lsp::LspResolver;
use configurant_scan::{Language, Proposals, scan_lang};

const SCHEMA: &str = r#"
[project]
name = "t"
version = "1.0.0"
schema_version = 1
"#;

fn modules() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/node/node_modules")
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).expect("run `npm ci --ignore-scripts` in tests/node") {
        let e = e.unwrap();
        let target = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy(&e.path(), &target);
        } else {
            std::fs::copy(e.path(), target).unwrap();
        }
    }
}

fn run(name: &str, server: &str, lang: Language, files: &[(&str, &str)]) -> Proposals {
    let dir = std::env::temp_dir().join(format!("cfg-scan-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (rel, text) in files {
        std::fs::write(dir.join(rel), text).unwrap();
    }
    if lang == Language::TypeScript {
        for package in ["@types/node", "undici-types", "typescript"] {
            copy(
                &modules().join(package),
                &dir.join("node_modules").join(package),
            );
        }
    }
    let script = modules().join(server);
    assert!(
        script.is_file(),
        "run `npm ci --ignore-scripts` in tests/node"
    );
    let args = [script.to_string_lossy().into_owned(), "--stdio".to_owned()];
    let mut ls = LspResolver::start("node", &args, &dir, Duration::from_secs(180))
        .expect("the language server must start");
    let p = scan_lang(&dir, &Schema::parse(SCHEMA).unwrap(), &mut ls, lang).unwrap();
    drop(ls);
    let _ = std::fs::remove_dir_all(&dir);
    p
}

/// Numbers, never text (#108).
fn check(p: &Proposals, rejected: usize) {
    let (unresolved, found, refused) = (p.unresolved, p.proposals.len(), p.rejected);
    assert!(
        !p.is_partial() && found == 2 && refused == rejected,
        "unresolved={unresolved} proposals={found} rejected={refused} (expected 0, 2, {rejected})"
    );
    let envs: Vec<_> = p.proposals.iter().map(|x| x.env.as_str()).collect();
    assert_eq!(envs, ["REAL_HOST", "REAL_TOKEN"]);
    assert_eq!(p.proposals[0].default_seen.as_deref(), Some("localhost"));
    assert!(p.proposals[1].secret);
}

#[test]
fn pyright_confirms_os_and_rejects_a_look_alike() {
    let p = run(
        "py",
        "pyright/langserver.index.js",
        Language::Python,
        &[(
            "app.py",
            "import os\n\nclass C:\n    def lookup(self, n): return n\n    getenv = lookup\n\n\
             a = os.getenv(\"REAL_HOST\", \"localhost\")\nb = os.environ[\"REAL_TOKEN\"]\n\
             c = C().getenv(\"OWN_THING\")\n",
        )],
    );
    check(&p, 1);
}

#[test]
fn the_typescript_server_confirms_process_env_and_rejects_a_look_alike() {
    let p = run(
        "ts",
        "typescript-language-server/lib/cli.mjs",
        Language::TypeScript,
        &[
            (
                "a.ts",
                "const a = process.env.REAL_HOST ?? \"localhost\";\n\
                 const b = process.env[\"REAL_TOKEN\"];\n\
                 function f(process: { env: Record<string, string> }) { return process.env.OWN_THING; }\n",
            ),
            (
                "tsconfig.json",
                "{\"compilerOptions\":{\"types\":[\"node\"]},\"include\":[\"*.ts\"]}\n",
            ),
        ],
    );
    check(&p, 1);
}

/// The server is told each file's language by `lsp-bridge`; told "plain text", it resolves nothing.
#[test]
fn the_typescript_server_reads_every_typescript_and_javascript_extension() {
    let p = run(
        "exts",
        "typescript-language-server/lib/cli.mjs",
        Language::TypeScript,
        &[
            ("a.tsx", "export const a = process.env.FROM_TSX;\n"),
            ("b.jsx", "export const b = process.env.FROM_JSX;\n"),
            ("c.mts", "export const c = process.env.FROM_MTS;\n"),
            ("d.cts", "export const d = process.env.FROM_CTS;\n"),
            ("e.mjs", "export const e = process.env.FROM_MJS;\n"),
            ("f.cjs", "exports.f = process.env.FROM_CJS;\n"),
            (
                "tsconfig.json",
                "{\"compilerOptions\":{\"types\":[\"node\"],\"allowJs\":true,\"jsx\":\"preserve\",\
                 \"module\":\"nodenext\"},\"include\":[\"*\"]}\n",
            ),
        ],
    );
    let (unresolved, found) = (p.unresolved, p.proposals.len());
    assert!(
        !p.is_partial() && found == 6,
        "unresolved={unresolved} proposals={found} (expected 0, 6)"
    );
}
