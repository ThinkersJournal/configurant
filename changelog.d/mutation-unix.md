kind: Mutation testing: the unix-only mutants run on Linux
---
Tests and docs only, no shipped code changed. The mutants a Windows host cannot reach were run on Linux: the whole of `configurant-secrets`
`file.rs` has no survivor (39 mutants, 35 caught, 4 unviable), and the two survivors in `exec/run.rs` (the mode a step asks for, an undo
that cannot look at its path) are killed by `tests/mutation_pass_unix.rs`. The README says what `explain` shows without `--file`, and
`docs/FRESH-EYES-TRIAL.md` records the sixth trial (0.14.8 from crates.io).
