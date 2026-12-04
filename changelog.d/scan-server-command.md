kind: configurant-scan: starting the language server
---
`--server <path>` naming the default server keeps its `--stdio` when no `--server-arg` is given (it was dropped, and the
Python and TypeScript scans timed out). On Windows a bare server name is also found as a `.cmd` shim in an absolute
`PATH` directory, as npm installs it. ROADMAP row 43. Tests: `crates/configurant-scan/tests/server_command.rs`.

A partial scan report also lists the file and line of every call the language server could not resolve (`Proposals::unresolved_sites`). ROADMAP row 42.

A Python `os.environ["X"]` read with no default at any read is proposed as `required` (`Proposal::required`, `schema_edit::NewValue::required`). ROADMAP row 44.

The README's "In your own project" code and schema are now built and compared in the tests (`tests/own_project`). ROADMAP row 45.
