kind: smaller `schema.rs`, a glossary, six dependencies refreshed, a lint reason
---
Findings of a whole-repository CodeRipper 0.52.0 sweep (`ROADMAP.md` rows 48 to 53): the schema's self-checks moved to `src/schema/check.rs` (MOD-005; no behaviour change, no public API change); `GLOSSARY.md` added (DOC-009); `indoc`, `jobserver`, `rustc-hash`, `zlib-rs`, `zune-core` and `zune-jpeg` taken to their newest versions in the lock file (SUP-015); the one `allow` without a reason now has one (GOV-010). Not ours, recorded in the ROADMAP: `generic-array` is held at 0.14.7 by `crypto-common`, and the duplicate `hashbrown` and `windows-sys` versions come from `eframe`, `wgpu`, `winit`, `petgraph` and `lsp-bridge`.

The advisory `portfolio` job now calls CodeRipper's reusable workflow at tag `v0.52.0` (commit `ccde62b9`), pinned by commit as before; it was the 0.48.1 commit. The workflow file sets which CodeRipper version it installs (`CODERIPPER_VERSION`, 0.48.27 at that commit), so the tool the job runs is whatever that file says, not 0.52.0.

CodeQL alert #46 (`rust/cleartext-logging`, `tests/known_bad.rs`, open on main since 2026-12-14): the assert in `an_unknown_migration_operation_suggests_too` no longer formats the parse error into its message, so no schema-error value flows into a log line. The test still asserts the same condition.
