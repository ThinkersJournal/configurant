kind: Tests: mutation pass over `configurant-secrets`, `configurant-secretant` and `configurant-web`
---
Whole-crate mutation testing (`cargo mutants --all-features`) of three workspace members, 252 mutants: the survivors are named in
`docs/MUTATION.md` with the tests that kill them or the reason none can. New tests: `Resolved` and error joining in `secrets`, the
unlock timeout in `secretant`, and the guard functions, style sheet, steps, buttons, idle handling, bool and restart rendering in
`web`. The two read-only tests in `known_bad_atomic_save.rs` now share one helper holding the single `allow`, so the GOV-010 count
returns to its old value. Verified by re-running each survivor alone with the new tests in the tree: 30 caught and 16 timeouts
(hangs the tests detect); the one survivor of that rerun (`page.rs` 136:27) is equivalent and named. Tests that waited on `Web::finished()` are now bounded, which turned 13 timeouts into caught mutants. Nothing in the shipped code changes.
