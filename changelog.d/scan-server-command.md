kind: configurant-scan: starting the language server
---
`--server <path>` naming the default server keeps its `--stdio` when no `--server-arg` is given (it was dropped, and the
Python and TypeScript scans timed out). On Windows a bare server name is also found as a `.cmd` shim in an absolute
`PATH` directory, as npm installs it. ROADMAP row 43. Tests: `crates/configurant-scan/tests/server_command.rs`.
