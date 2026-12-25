# configurant-scan

Scan assist for [ConfigurAnt](https://github.com/ThinkersJournal/configurant): finds the environment variables a
Rust, Python or TypeScript/JavaScript project reads and proposes `[[value]]` entries for its schema. It only suggests; a human accepts, and the
schema text is edited with `configurant::schema_edit::add_value`. See `docs/SCAN.md`.

Candidates are found in the source text; a language server confirms what each one resolves
to: `std::env` (rust-analyzer), `os` (pyright), `process.env` from `@types/node` (typescript-language-server). A call the server cannot resolve is counted as unresolved and the result is marked partial, never
presented as complete. A name that looks like a secret is proposed as `secret = true` with no default.

    configurant-scan configurant.toml --root .
    configurant-scan configurant.toml --root . --accept APP_HOST --write
    configurant-scan configurant.toml --root . --lang python
    configurant-scan configurant.toml --root . --lang typescript

The first argument is the schema file it reads and, with `--accept ... --write`, edits. It is a TOML file that must already start with
a `[project]` table (`name`, `version`, `summary`, `schema_version = 1`): a minimal one is

```toml
[project]
name = "demo"
version = "1"
summary = "demo"
schema_version = 1
```

A default is found only when the call is followed at once by `.unwrap_or(<literal>)` (a string, `true`/`false` or an integer, with an optional `.ok()` between); a named constant, `unwrap_or_else` and `unwrap_or_default()` give no default and no warning. The proposed type follows the literal (`int`, `bool`) and is `string` when there is none.

Without `--accept` it prints the proposals (`APP_HOST -> app.host (string) default localhost at src/main.rs:4`) and changes nothing.
`--accept NAME` (repeatable) prints the schema with that value added; `--accept NAME --write` saves the old file as `<schema>.bak` and writes
the new one, and refuses to run if that `.bak` already exists. `--lang` is `rust` unless you say `python` or `typescript`; `--wait <seconds>`
is how long it waits for the server (`--help` lists the rest).

Each language needs its server installed and on the PATH, which this crate does not install: `rust-analyzer` (and a `Cargo.toml` in the
project, or it resolves nothing and the run ends partial), `pyright-langserver`, `typescript-language-server`. The TypeScript scan with `typescript-language-server` needs TypeScript 5 beside the project (`npm install typescript@5`). With TypeScript 7 beside the project, scan on TypeScript 7's own server instead: `--server node_modules/@typescript/typescript-<os>-<arch>/lib/tsc --server-arg=--lsp --server-arg=-stdio` (the platform package npm installed; `tsc.exe` on Windows).

Exit code 0 complete, 2 partial (the server could not resolve every call, or a file was not scanned), 1 error.

Licensed under MIT OR Apache-2.0.
