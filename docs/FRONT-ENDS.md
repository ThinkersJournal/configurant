<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# What each front end does

CireSnave, 2026-11-07: the GUI, TUI and command line should offer the same functionality. This table records where they do and do not,
read from the sources on 2026-12-28 (`src/main.rs`, `crates/configurant-tui/src`, `crates/configurant-gui/src`). The browser wizard
(`configurant-web`) walks the steps of a schema and is not in the table.

| What | Command line (`configurant`) | Terminal (`configurant-tui`) | Window (`configurant-gui`) |
|---|---|---|---|
| Set a value and save the file | `set` | yes | yes |
| Check a schema | `check` | at start: a bad schema is refused | at start: a bad schema is refused |
| What each value is for | `describe` | detail of the selected value | detail of the selected value |
| Which layer a value came from | `explain` | detail of the selected value | detail of the selected value |
| Carry a file to the schema's config version, or back | `migrate` | at start for an outdated file; key `m` | at start for an outdated file; "Migrate" |
| Carry one mounted fragment back | `migrate --mount-to` | key `m` (with `--mount`) | "Migrate" (with `--mount`) |
| Copy data between storage backends | `transfer` | when the backend is changed | when the backend is changed |
| Add schema entries from a scan of a project | the separate `configurant-scan` program | `--scan`, key `a` | `--scan`, "Add from scan" |
| Host settings block, JSON Schema, keys the code asks for | `project`, `json-schema`, `keys` | not offered | not offered |

The last row is not proposed as work: those three print text for a developer's build or editor, which a form has no use for.
