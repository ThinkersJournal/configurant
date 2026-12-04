// SPDX-License-Identifier: MIT OR Apache-2.0
//! The languages a scan reads, and the Python and TypeScript/JavaScript candidates. Text only, as in
//! [`rust`](crate::rust): the language server confirms what each candidate resolves to.

use std::path::Path;
use std::str::FromStr;

use crate::rust::{self, Api, Arg, Candidate};

/// A language the scan can read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Language {
    /// Reads `std::env` in `.rs` files; the default.
    #[default]
    Rust,
    /// Reads `os.getenv` and `os.environ` in `.py` files.
    Python,
    /// TypeScript and JavaScript.
    TypeScript,
}

const NAMES: [(&str, Language); 3] = [
    ("rust", Language::Rust),
    ("python", Language::Python),
    ("typescript", Language::TypeScript),
];

/// A `--lang` value that is none of the supported ones.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown language `{given}`; did you mean `{suggestion}`? (rust, python, typescript)")]
pub struct UnknownLanguage {
    given: String,
    suggestion: &'static str,
}

impl FromStr for Language {
    type Err = UnknownLanguage;

    fn from_str(s: &str) -> Result<Language, UnknownLanguage> {
        if let Some((_, l)) = NAMES.iter().find(|(n, _)| *n == s) {
            return Ok(*l);
        }
        // The name sharing the most characters; good enough for three choices.
        let shared = |n: &str| n.chars().filter(|c| s.contains(*c)).count() * 100 / n.len();
        let suggestion = NAMES
            .iter()
            .map(|(n, _)| *n)
            .max_by_key(|n| shared(n))
            .unwrap_or("rust");
        Err(UnknownLanguage {
            given: s.to_owned(),
            suggestion,
        })
    }
}

impl Language {
    /// Extensions scanned.
    pub(crate) fn extensions(self) -> &'static [&'static str] {
        match self {
            Language::Rust => &["rs"],
            Language::Python => &["py"],
            Language::TypeScript => &["ts", "js"],
        }
    }

    /// Extensions of the language that cannot be scanned: `lsp-bridge` opens them as plain text.
    pub(crate) fn unsupported_extensions(self) -> &'static [&'static str] {
        match self {
            Language::TypeScript => &["tsx", "jsx", "mts", "cts", "mjs", "cjs"],
            _ => &[],
        }
    }

    pub(crate) fn skips_dir(self, name: &str) -> bool {
        name.starts_with('.')
            || match self {
                Language::Rust => name == "target" || name == "node_modules",
                Language::Python => {
                    matches!(
                        name,
                        "venv" | "__pycache__" | "site-packages" | "node_modules"
                    )
                }
                Language::TypeScript => matches!(name, "node_modules" | "dist" | "build"),
            }
    }

    /// Is `path` (where the server says the identifier is defined) the real environment API?
    pub(crate) fn is_env_definition(self, path: &str) -> bool {
        match self {
            Language::Rust => path.ends_with("/library/std/src/env.rs"),
            Language::Python => {
                path.ends_with("/stdlib/os/__init__.pyi") || path.ends_with("/Lib/os.py")
            }
            Language::TypeScript => path.ends_with("/@types/node/process.d.ts"),
        }
    }

    /// Candidates in one file's text.
    pub(crate) fn candidates(self, file: &Path, text: &str) -> Vec<Candidate> {
        match self {
            Language::Rust => rust::candidates(file, text),
            Language::Python => script(file, text, &PYTHON, "#"),
            Language::TypeScript => script(file, text, &NODE, "//"),
        }
    }
}

/// How the name follows the needle.
#[derive(Clone, Copy)]
enum Shape {
    /// `f(name[, default])`
    Call,
    /// `m[name]`
    Index,
    /// `process.env.NAME`, `process.env["NAME"]`
    Member,
}

type Needle = (&'static str, Api, usize, Shape);

const PYTHON: [Needle; 3] = [
    ("getenv(", Api::PyGetenv, 0, Shape::Call),
    ("environ.get(", Api::PyEnvironGet, 0, Shape::Call),
    ("environ[", Api::PyEnvironItem, 0, Shape::Index),
];

const NODE: [Needle; 1] = [("process.env", Api::NodeEnv, 8, Shape::Member)];

fn script(file: &Path, text: &str, needles: &[Needle], comment: &str) -> Vec<Candidate> {
    let mut starts = vec![0usize];
    starts.extend(text.match_indices('\n').map(|(i, _)| i + 1));
    let mut found: Vec<(usize, Candidate)> = Vec::new();
    for &(needle, api, ident_off, shape) in needles {
        for (at, _) in text.match_indices(needle) {
            let after = at + needle.len();
            if rust::glued(text, at)
                || text[after..]
                    .chars()
                    .next()
                    .is_some_and(|c| matches!(shape, Shape::Member) && is_ident(c))
            {
                continue;
            }
            let line = starts.partition_point(|&s| s <= at) - 1;
            if text[starts[line]..at].contains(comment) {
                continue;
            }
            let Some((arg, default)) = read(text, after, shape) else {
                continue;
            };
            let col = text[starts[line]..at + ident_off].encode_utf16().count() as u32;
            found.push((
                at,
                Candidate {
                    file: file.to_path_buf(),
                    line: line as u32,
                    col,
                    api,
                    arg,
                    default,
                },
            ));
        }
    }
    found.sort_by_key(|(at, _)| *at);
    found.into_iter().map(|(_, c)| c).collect()
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The name and default read at `at`; `None` when this is a write.
fn read(text: &str, at: usize, shape: Shape) -> Option<(Arg, Option<String>)> {
    let dynamic = Some((Arg::Dynamic, None));
    match shape {
        Shape::Call => {
            let Some((name, end)) = quoted(text, rust::skip_ws(text, at)) else {
                return dynamic;
            };
            let end = rust::skip_ws(text, end);
            match text[end..].chars().next() {
                Some(')') => Some((Arg::Literal(name), None)),
                Some(',') => {
                    let d = literal(text, rust::skip_ws(text, end + 1));
                    Some((Arg::Literal(name), d))
                }
                _ => dynamic,
            }
        }
        Shape::Index => index(text, at),
        Shape::Member => {
            let rest = &text[at..];
            if let Some(member) = rest.strip_prefix('.') {
                let name: String = member.chars().take_while(|c| is_ident(*c)).collect();
                if name.is_empty() {
                    return dynamic;
                }
                after_read(text, at + 1 + name.len(), name)
            } else if rest.starts_with('[') {
                index(text, at + 1)
            } else {
                // The whole object is handed on or destructured: the names are not here.
                dynamic
            }
        }
    }
}

/// `"NAME"]` at `at`.
fn index(text: &str, at: usize) -> Option<(Arg, Option<String>)> {
    let Some((name, end)) = quoted(text, rust::skip_ws(text, at)) else {
        return Some((Arg::Dynamic, None));
    };
    let end = rust::skip_ws(text, end);
    if !text[end..].starts_with(']') {
        return Some((Arg::Dynamic, None));
    }
    after_read(text, end + 1, name)
}

/// What follows a subscript or member read: an assignment (not a read) or a `??` / `||` default.
fn after_read(text: &str, at: usize, name: String) -> Option<(Arg, Option<String>)> {
    let at = rust::skip_ws(text, at);
    let rest = &text[at..];
    if rest.starts_with('=') && !rest.starts_with("==") {
        return None;
    }
    let default = if rest.starts_with("??") || rest.starts_with("||") {
        literal(text, rust::skip_ws(text, at + 2))
    } else {
        None
    };
    Some((Arg::Literal(name), default))
}

/// A `"..."` or `'...'` literal with no escapes.
fn quoted(text: &str, at: usize) -> Option<(String, usize)> {
    let q = text[at..]
        .chars()
        .next()
        .filter(|c| matches!(c, '"' | '\''))?;
    let body = &text[at + 1..];
    let s = &body[..body.find(q)?];
    if s.is_empty() || s.contains('\\') || s.contains('\n') {
        return None;
    }
    Some((s.to_owned(), at + s.len() + 2))
}

/// A literal default: a string, a boolean or an integer.
fn literal(text: &str, at: usize) -> Option<String> {
    if let Some((s, _)) = quoted(text, at) {
        return Some(s);
    }
    let token: String = text[at..]
        .chars()
        .take_while(|c| is_ident(*c) || *c == '-')
        .collect();
    match token.as_str() {
        "true" | "True" => Some("true".to_owned()),
        "false" | "False" => Some("false".to_owned()),
        _ => token.parse::<i64>().ok().map(|i| i.to_string()),
    }
}
