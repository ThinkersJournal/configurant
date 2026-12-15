kind: **BREAKING**: take `persistant` 0.29
---
`persistant` moves from 0.21 to 0.29 (`configurant`, `configurant-gui`, `configurant-tui`). `configurant::persistant` re-exports `Durability`, `EndpointSpec` and `Endpoint` from it, so code using that module must move its own `persistant` dependency to 0.29 (row added to `docs/UPGRADING.md`). No source change was needed: `cargo check --workspace --all-features --all-targets` and `cargo test --workspace --all-features` pass. ROADMAP rows 46 (this) and 47 (`App` size, candidate) added.
