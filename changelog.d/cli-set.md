kind: `configurant set`
---
`configurant set SCHEMA FILE KEY=VALUE...` sets values in a configuration file through the same `edit::Session` the terminal and window programs use: it prints the new text, and writes it (saving `<file>.bak` first) only with `--write`. A secret is refused and no error shows a bare argument. Five tests in `tests/cli_set.rs`.
