<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Mutation testing

`cargo-mutants` 27.1 changes one thing in the code at a time (a `>` to `>=`, a body to `Default::default()`) and runs the
tests. A mutant the tests do not fail on is a **survivor**: either a real gap (write a test) or an **equivalent** mutant (the
changed code does the same thing, so no test can tell). Run it per file, with every feature, because the module tests are
feature-gated and show false survivors without them:

    python C:/Projects/tools/build-slot.py -- cargo mutants --package configurant --all-features --file src/config.rs \
        --output <dir> --jobs 1 --timeout-multiplier 3

About 25 to 60 seconds per mutant. The first sweep of 2026-12-16 ran on 0.14.0 (`13f0c19`).

## Pass of 2026-12-16 (0.14.0): `src/typo.rs`, `src/config.rs`, `src/modules/ports.rs`, `src/modules/paths.rs`, `src/schema/check.rs`

| File | Mutants | Caught | Missed | Timeout | Unviable |
|---|---|---|---|---|---|
| `src/typo.rs` | 17 | 17 (after 3 tests; 14 before) | 0 | 0 | 0 |
| `src/config.rs` | 133 | 93 | 15 | 3 | 22 |
| `src/modules/ports.rs` | 72 | 70 | 1 | 0 | 1 |
| `src/modules/paths.rs` | 91 | 78 | 10 | 0 | 3 |
| `src/schema/check.rs` | 60 | partial at the time of writing (33 caught, 3 missed of 38) | | | |

The counts are of the first run. Each survivor of those four files was then handled below and the survivors rerun alone
(27 mutants: 24 caught, 3 missed, all equivalent). `check.rs` was still running; its three survivors so far are covered. The
rest of `check.rs` and the files not yet run (`migrate.rs`, `schema.rs`, `edit.rs`, `keycheck.rs`, `modules/logging.rs`)
belong to the next pass.

### Killed (tests added)

- `config.rs` 263, 303: a `config_version` of 0, below 0 or above `u32::MAX` is a wrong type, not a "newer file"
  (`known_bad.rs`, `known_bad_fragment_migrations.rs`). `config.rs` 356: an empty table under an unknown key is still an
  unknown key.
- `config.rs` 590, 591: a bool flag stands alone; a flag with no value, at the end or before another flag, is a named
  error and never a panic (`known_bad_mutation_pass.rs`). 788 to 806: typed access reads the float, the bool and the
  path, and the wrong type is a named error. 984: `Debug` shows a plain value and hides a secret.
- `typo.rs`: the edit distance and the suggestion limit.
- `paths.rs` 137, 190, 191, 388: which way a path is not absolute; a foreign drive is outside the allowed directory, a
  root with no drive cannot be checked; on Unix the `within` check is case-sensitive.
- `ports.rs` 206: a host of 253 characters loads, 254 is refused.
- `check.rs` 18, 78, 83: a step id may hold `-` and `_`; `choices` on a non-enum and a one-sided range on text are refused.

### Equivalent (no test can tell, and why)

- `config.rs` 263:46 and 303:46, `n > current` to `n >= current`: the arm before it takes `n == current`, so the changed
  comparison is never reached with equal values.
- `paths.rs` 130, delete `Anchor::Any`: the arm is `{}` and the arm after it is `_ => {}`.
- `paths.rs` 191:32, `*prefix == Rooted` to `!=`: the guard is `p.is_absolute() || (Rooted && Unix)`. On Unix a rooted
  path is already absolute and no other prefix is parsed there, so the second operand never decides.
- `paths.rs` 226, `list_choices` to `vec![]`: it already returns an empty vector.

### Timeouts (justified, not killed)

- `config.rs` 561 (`i += 1` to `-=` or `*=`) and 568 (`+=` to `*=`): the loop counter of the command-line scanner. A counter that
  does not advance never ends, so the run is stopped by the timeout. A hang is a failure the tests do detect, only slowly.
