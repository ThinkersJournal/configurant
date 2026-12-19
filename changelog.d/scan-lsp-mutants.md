kind: Mutation testing: the language-server grace is pinned by a real-server test
---
Tests and docs only, no shipped code changed. A new test asks a real `rust-analyzer` for a name it resolves and then for one it cannot,
and checks the miss comes back after the short grace (not at once, not after the whole wait). The mutants of `lsp.rs` lines 124 and 135
were run against it: the grace conditions are caught; the server's shutdown on drop is named in `docs/MUTATION.md` as not observable.
