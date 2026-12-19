kind: the tui and gui binaries' start-up helpers moved into a public `launch` module
---
No behaviour change. In each of `configurant-tui` and `configurant-gui`, `write` (the confirmed text saved with its `.bak`), `endpoint_answers`
(the `--endpoint` answers, checked before the screen opens, never echoed) and `persistant_module` (the PersistAnt module the flags describe)
moved out of `main.rs` into a new public `launch` module so tests can call them; the public API of each crate gains those three functions and
nothing else. The ten mutants they carried in `main.rs` are now pinned by `tests/mutation_pass_launch.rs` (see `docs/MUTATION.md`, PR 9).
