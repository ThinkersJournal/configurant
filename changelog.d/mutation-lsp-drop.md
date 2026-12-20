kind: the scan language server is asked to shut down when a scan ends; lsp-bridge floor 0.4.7
---
`configurant-scan` now requires `lsp-bridge` 0.4.7 or later, which sends `shutdown` and `exit` when a ready server is stopped. A new test with a fake language server checks that dropping an `LspResolver` asks the server to shut down once, and `docs/MUTATION.md` PR 12 records that the `Drop::drop` mutant is killed by it.
