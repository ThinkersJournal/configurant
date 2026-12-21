kind: raise five dependency floors to the latest releases; docs/SCAN.md names the current binary, front ends and lsp-bridge floor
---
Minimum versions are now `tokio` 1.55.0, `httpant` 0.10.10, `secretant` 0.3.5, `sha2` 0.11.3 and `url` 2.5.9. `Cargo.lock` is refreshed to match. `docs/SCAN.md` names the `configurant-scan` binary, says the TUI and GUI have an "Add from scan" step, and gives the `lsp-bridge` floor this crate requires.
