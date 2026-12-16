kind: smaller `schema.rs`, a glossary, six dependencies refreshed, a lint reason
---
Findings of a whole-repository CodeRipper 0.52.0 sweep (`ROADMAP.md` rows 48 to 53): the schema's self-checks moved to `src/schema/check.rs` (MOD-005; no behaviour change, no public API change); `GLOSSARY.md` added (DOC-009); `indoc`, `jobserver`, `rustc-hash`, `zlib-rs`, `zune-core` and `zune-jpeg` taken to their newest versions in the lock file (SUP-015); the one `allow` without a reason now has one (GOV-010). Not ours, recorded in the ROADMAP: `generic-array` is held at 0.14.7 by `crypto-common`, and the duplicate `hashbrown` and `windows-sys` versions come from `eframe`, `wgpu`, `winit`, `petgraph` and `lsp-bridge`.

The advisory `portfolio` job now uses CodeRipper 0.52.0 (tag `v0.52.0`, commit `ccde62b9`, published to crates.io), pinned by commit as before; it was 0.48.1.
