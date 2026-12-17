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
| `src/schema/check.rs` | 60 | 55 | 3 | 0 | 2 |

The counts are of the first run. Each survivor of those files was then handled below and the survivors rerun alone
(27 mutants: 24 caught, 3 missed, all equivalent).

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

## Pass of 2026-12-17 (0.14.1): `src/migrate.rs`, `src/schema.rs`, `src/edit.rs`, `src/keycheck.rs`, `src/modules/logging.rs`

The same run as above, on `13f0c19`, which does not have the first pass's tests: the survivors were taken from its lists, then rerun
alone in a tree with the new tests.

| File | Mutants | Caught | Missed | Timeout | Unviable |
|---|---|---|---|---|---|
| `src/migrate.rs` | 89 | 74 | 9 | 0 | 6 |
| `src/schema.rs` | 142 | 95 | 22 | 1 | 24 |
| `src/edit.rs` | 52 | 38 | 4 | 0 | 10 |
| `src/keycheck.rs` | 54 | 49 | 5 | 0 | 0 |
| `src/modules/logging.rs` | 51 | 34 | 9 | 0 | 8 |

### Killed (tests added)

- `migrate.rs`: `migrate_back` and `migrate_mount_back` accept a target equal to the file's version (nothing to do) and refuse
  0 and a target above it; an older file goes back like a current one; a mount carried back still writes its version when
  nothing needed renaming; restoring a dropped value that is already in place is not a collision.
- `schema.rs`: a flag is refused for each way it can be wrong (not `--`, too short, holds `=`, holds a space); an integer is not
  below the same number written as a float; a parse error names its line and column; colliding section titles get `-2`, `-3`;
  a mount override may set none of the thirteen other fields.
- `edit.rs`: a directory in the way is named "not a file", a read-only file "read-only" and left alone; `Debug` of a `Session` names
  itself.
- `keycheck.rs`: a source that starts with a blank line is checked on the right line; a directory adds up the computed names of
  all its files; an escaped or multi-line literal is computed, not a key; a turbofish cut off by a statement end is not a call.
- `logging.rs`: a refused token is quoted, cut at 32 characters with `...`, and control characters are escaped; each alias
  (`err`, `fatal`, `critical`, `dbg`, `none`, `silent`, `quiet`) and the two-character minimum are suggested as designed.

### Equivalent or a judgement (no test can tell, and why)

- `migrate.rs` 351, `from == to` to `!=` in `finish`: `toml_edit` writes a parsed document back as the exact text it was given, so
  returning the original text and re-printing the document give the same bytes.
- `edit.rs` 410, `kind() == NotFound` to `true` in `save_with_backup`: a metadata error that is not "not found" makes the later write fail
  too, and both ends refuse with "cannot write". I found no input where a save succeeds in one and not the other; this is a
  judgement from reading the code, not a proof.

### Timeouts (justified, not killed)

- `schema.rs` 822 and 824 in `effective_steps` (`==` to `!=`, `+=` to `*=` or `-=`): the counter that numbers colliding step ids
  no longer advances, so the loop never ends and the run is stopped by the timeout. A hang is a failure the tests do detect.

## Workspace members (2026-12-17, PR 1: secrets, secretant, web)

Same method (`cargo mutants --package <member> --all-features --jobs 1 --timeout-multiplier 3`); each survivor was then re-run
on its own, with the new tests in the tree, to prove the kill.

| Member | Mutants | Caught | Missed | Timeout | Unviable |
| --- | --- | --- | --- | --- | --- |
| `configurant-secrets` | 69 | 49 | 13 | 0 | 7 |
| `configurant-secretant` | 17 | 13 | 1 | 0 | 3 |
| `configurant-web` | 166 | 108 | 25 | 19 | 14 |

### Killed (tests added)

- `secrets` `lib.rs`: several errors are joined by single newlines (no leading or trailing one); `Resolved` says whether it holds
  anything and its `Debug` lists keys only, never a value (secret-masking `Debug`, killed first).
- `secretant` `lib.rs` 49: a store that does not unlock within its timeout is `TimedOut`, not `Unreachable`.
- `web` `guard.rs`: the constant-time compare tells swapped and equal-offset differences apart; a token is 32 hex digits and never
  repeats; `Origin` and `Host` accept only this server's two names and port; `%XX` decodes in either case, a malformed or cut-short
  escape is kept.
- `web` `lib.rs` and `page.rs`: a post of a few KB is accepted (the 64 KiB limit); the style sheet is served with its type to a
  session only; back and goto move between steps; buttons and progress show only where they apply; activity keeps the wizard alive;
  a bool is a true/false select; a restart value says so on the review; a missing file is created on confirm (`actor.rs` 189: the guard forced `false` is caught, forced `true` times out).

### Equivalent or a judgement

- `secrets` `lib.rs` 88 (`interface_version -> 1`): equal while `SOURCE_INTERFACE_VERSION == 1`.
- `secrets` `lib.rs` 281:44 and 283:16 in `resolve`: the schema parser already refuses a malformed `source`, so no schema reaches
  the defensive check; a test cannot get there through the public API.
- `web` `guard.rs` 58:62 (`|` to `^`): the two nibbles occupy disjoint bits.
- `web` `page.rs` 136:27 (`&&` to `||` in `ty == "bool" && choices.is_empty()`): the schema allows `choices` only on an enum, so a
  bool never has choices and both forms agree on every value that reaches the branch.
- `web` `page.rs` 124 (`||` to `&&`): `editable` is `!secret` (`edit.rs` 142), so `secret` implies `!editable`.
- `web` `lib.rs` 183 (`30 * 60` to `30 + 60`): the default idle time is not observable in test time (a 90 second wizard against a
  1800 second one); the `/` form is killed (a zero idle time stops at once, and a test sees it does not).

### Not verified on this host

- `secrets` `file.rs` 88:36 and 113 (three mutants): the symlink and group/other-permission checks are `#[cfg(unix)]`, so their
  tests do not run on this Windows host. The unix tests exist (`a_symlink_that_leaves_the_directory...`,
  `a_file_readable_by_group_or_others_is_refused...`); whether they kill these mutants is not proven here.

### Not yet killed

- `web` `page.rs` 218 (the follow-up steps list on the review) needs a module registry in the test setup; it goes to the next pass.

### Timeouts (justified, not killed)

- `web`: 19 in the first run and 15 in the rerun are mutants that make a request or the actor loop hang or answer nothing
  (`ask -> None`, `has_session -> false`, `post_event` arms deleted, `random_token` empty); the test run stops at the timeout, which
  is a failure the tests detect.
