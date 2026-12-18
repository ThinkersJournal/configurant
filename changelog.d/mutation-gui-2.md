kind: Tests: `configurant-gui` mutation next pass, and the jobs and target directory of the runs recorded
---
Four more survivors of the whole-crate `cargo mutants` run of `configurant-gui` are killed: the quit chord (Command-Q quits, a plain Q
does not), the detail pane's choices line, the Scanning screen and the edit box's focus rule (leaving it with Tab does not stage a
value). Verified by re-running each alone at `--jobs 1`: 4 caught. The 13 left are named in `docs/MUTATION.md` with the reason, and the
file now records that every run used `--jobs 1` with a target directory of its own. Nothing in the shipped code changes.
