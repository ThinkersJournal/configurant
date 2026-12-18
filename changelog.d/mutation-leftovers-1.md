kind: Tests: mutation pass on the root files not yet mutated and the reachable leftovers; the dependency lock refreshed; a test temp-directory flake fixed
---
Mutation-tested `exec/run.rs`, `exec.rs`, `persistant/transfer.rs`, `wizard.rs`, `view.rs`, `project.rs`, `value.rs` and `json_schema.rs`
one file per run at `--jobs 1`, and killed the survivors that a test can reach (the rest are named in `docs/MUTATION.md` with their
reasons), plus the `web` follow-up-steps list and the `tui` copy spinner. Refresh `Cargo.lock` (serde, serde_json: persistant 0.30.20,
toml_edit 0.25.22) and raise the floors in the manifests to match. Three executor tests named their temporary directory by process id and
never cleared it, so a reused process id failed with `StateMismatch` or `AlreadyExists`; they now start from an empty directory.
Tests and docs only: nothing in the shipped code changes.
