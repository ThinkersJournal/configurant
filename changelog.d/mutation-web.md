kind: mutation pass of the web wizard
---
`docs/MUTATION.md` records a mutation pass of `configurant-web` (166 mutants) with three new tests: the default idle limit, a settings file that cannot be read is left alone, and a bool whose module offers choices lists them. Dependency floors raised to the newest releases: `httpant` 0.11.1, `secretant` 0.3.13, `tokio` 1.55.1, `thiserror` 2.0.27; the lock file updated. `docs/SECRET-SOURCES.md` 4b proposes, without building it, a permission check for the `file` source on Windows.
