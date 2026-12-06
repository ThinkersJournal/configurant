kind: **BREAKING**: `persistant` 0.21.0; configurant-scan fixes
---
The `persistant` requirement moves from 0.19.0 to 0.21.0 (`unisql` 0.28.0). Its types are part of `configurant::persistant`, so a program that names `persistant` itself must move with it.
No configurant code changed: nothing here uses `chrono`, sqlx's `chrono` feature or `sql-chrono`, all of which 0.20.0 removed or deprecated.
From 0.21.0, MySQL and MariaDB key-value batches lock per-key rows, not one global row: processes on the old and new version sharing a store do not exclude each other on that lock.

`--server <path>` naming the default server keeps its `--stdio` when no `--server-arg` is given (it was dropped, and the
Python and TypeScript scans timed out). On Windows a bare server name is also found as a `.cmd` shim in an absolute
`PATH` directory, as npm installs it. ROADMAP row 43. Tests: `crates/configurant-scan/tests/server_command.rs`.

A partial scan report also lists the file and line of every call the language server could not resolve (`Proposals::unresolved_sites`). ROADMAP row 42.

A Python `os.environ["X"]` read with no default at any read is proposed as `required` (`Proposal::required`, `schema_edit::NewValue::required`). ROADMAP row 44.

The README's "In your own project" code and schema are now built and compared in the tests (`tests/own_project`). ROADMAP row 45.

The README's `type` comment now says that tables and maps are declared with `[[table]]` and `[[map]]`, not as a `type`.

The locked `httpant` moves from 0.9.0 to 0.9.6; the requirement is unchanged.
