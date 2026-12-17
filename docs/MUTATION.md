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

### Timeouts, each named

In the first run `web` had 19 timeouts, `secrets` and `secretant` none. A timeout means the test run hit its limit; the cause is one of
two things, named per mutant.

**A test waited on `Web::finished()` and the confirm never reached the wizard** (the default idle time is 30 minutes, and the test had
no bound of its own, so the mutant looked like a hang). This was a missing timeout in my tests, not in the shipped code. The two
walk tests now wait through `finished_soon` (20 s), and the 13 mutants below were re-run with it: **13 caught**.

- `lib.rs` 70:28 (`64 * 1024` to `64 / 1024`): the limit is zero, every post is refused.
- `lib.rs` 257:40 (`!` deleted in `check`): every POST is refused as not from this page.
- `lib.rs` 269:5 (`has_session` false): the session path is never accepted.
- `lib.rs` 313:5 (`ask` returns `None`): every event answers an error.
- `lib.rs` 374:5 (`post_event` returns an empty response).
- `lib.rs` 377:8 (`!` deleted before `has_session`): a request with the right session is refused.
- `lib.rs` 392:24 (`==` to `!=` on the action text) and 397:9, 399:9 (the `next` and `confirm` arms deleted): the walk cannot
  reach the confirm.
- `actor.rs` 105:5 (`answer` does nothing), 149:5 (`apply` returns `None`), 151:42 (`==` to `!=` on the changed-box check) and
  175:5 (`take_event` returns `None`): an event is dropped or never applied, so nothing is written.

**The mutant itself loops forever** (the tests detect it as a failure by the timeout; nothing to fix in the tests):

- `guard.rs` 59:19 (`i += 2` to `-= 2`) and 63:11 (`i += 1` to `*= 1`) in `percent_decode`: the index no longer advances.

Four more timeouts of the first run (`guard.rs` 19:5 `random_token` empty, 40:5 `origin_ok` false, 43:12 and 43:50 in `origin_ok`)
are caught by the new `guard.rs` unit tests, which need no server and so cannot hang. One more, `actor.rs` 189:19 (the `NotFound`
guard forced `true`), was a miss in the first run and a timeout in the proof run (it hangs the same way); with `finished_soon` it
now fails fast, but that single mutant was not re-run after the change.

Totals for the 43-mutant proof run (before `finished_soon`): 30 caught, 16 timeouts, 1 equivalent miss. After it, 13 of the 16
timeouts are caught; the 2 `percent_decode` loops and `actor.rs` 189 remain timeouts or are unproven.
