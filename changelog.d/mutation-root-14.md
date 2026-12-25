kind: five more root-crate files have a mutation pass with known-bad tests
---
`docs/MUTATION.md` records the mutation pass over `module`, `main`, `lib`, `persistant` and `schema` of the root crate. Ten mutants that no test caught now each have one: `module.rs` `validate_all` and the `ChoiceList::on_change` guard (`tests/mutation_pass_root_module.rs`), the progress lines of `configurant transfer` and the empty parts of `--mount NAME=FILE` (`tests/mutation_pass_root_main.rs`). Two further mutants are equivalent and named with their reasons.
