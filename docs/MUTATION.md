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

## How the runs were made (jobs and target directory)

Every recorded `cargo mutants` run, in all the sections of this file, used `--jobs 1` (31 invocations checked against the session
record on 2026-12-17; none used a higher value, and none ran without the flag). Each run or chain used its own `CARGO_TARGET_DIR`
(`configurant-mut2-target` for the member chain, `configurant-kill-target`, `configurant-kill4*-target` for the re-runs), so no two
mutant runs shared a target directory at the same time. A later `cargo test` of mine sometimes reused a directory after a run had
ended; none ran beside a mutant run of the same member, as far as the log order shows. Until it is proven safe to do otherwise, use
`--jobs 1`, or a target directory of its own per job.

## Workspace members, PR 2 (2026-12-17: tui, gui, scan)

Same method as above (`cargo mutants --package <member> --all-features --jobs 1 --timeout-multiplier 3`), then each survivor
group re-run alone with the new tests in the tree. A "survivor" below is a mutant that was missed or timed out in the whole-member
run; "left" is what no re-run caught.

| Member | Mutants | Caught | Missed | Timeout | Unviable | Survivors (missed + timeout) | Caught by re-run | Timeout in re-run | Left |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `configurant-tui` | 168 | 80 | 47 | 0 | 41 | 47 | 32 | 7 | 8 |
| `configurant-gui` | 103 | 44 | 35 | 1 | 23 | 36 | 12 | 7 | 17 |
| `configurant-scan` | 259 | 201 | 36 | 2 | 20 | 38 | 30 | 0 | 8 |

A re-run timeout is the mutated binary hanging under a test (it goes on to open a terminal or window instead of refusing), which
the timeout reports; it counts as detected, as in the earlier timeouts. "Left" is computed as survivors minus caught minus
re-run timeouts, over every re-run output, and each is named below.

### Killed (tests added)

- `tui` and `gui` `scan_ui.rs`: the `Debug` of a scan job names its root and server and never the schema text; a missing server or
  an unparseable schema is a scan error, not an empty result; the header names computed reads and shows no conflict line when
  there is none.
- `tui` `lib.rs`: `Up`/`k`, `u` unstage, `q`/`Esc` quit, `Backspace`, review `n`/`Esc` back; the list, edit and scan hints; the
  proposal list's `Up`/`k` and `Esc`/`q`; the endpoint prompt's per-backend hint, active-line marker, `Tab`, `Enter`, `Backspace`
  and `Esc`; the Scanning screen and its spinner; the review's restart line and plan line.
- `gui` `lib.rs`: the endpoint hints; the review's restart line and plan line; only `Enter` in an endpoint box starts the copy, not
  leaving it.
- `tui` and `gui` `main.rs`: a schema that cannot be read or parsed, a config path that is a directory (but a missing file is fine),
  and a wrong `--endpoint` answer each exit 2 with one line naming the cause, and an answer is never echoed. The mutants that make
  the binary go on to open the terminal or window instead of refusing hang under the test, which the timeout reports (7 per member).
- `scan` `rust.rs`, `lang.rs`, `lib.rs`: the Rust reader's line and UTF-16 column of the identifier, comment handling, a macro's
  second argument, computed and escaped and multi-line names, the default shapes (string, boolean, integer, `-5`, `1_000`, not a
  float or a call), `source_files` order; the Python and TypeScript readers' defaults, writes versus reads, look-alikes and the
  line and column handed to the server; the secret-name test by word and by ending; the guessed key; the report's computed-name and
  look-alike lines; the TypeScript default server and its `--stdio`.

### Equivalent or a judgement (no test can tell, and why)

- `scan` `rust.rs` 172:55 (`end + 1` to `end - 1` or `end * 1`, after the comma of a macro's first argument): the offset is read only
  for a function read followed by `.unwrap_or`, and a function read has no second argument.
- `scan` `main.rs` 77:23 (`||` to `&&` in `on_path`): the only difference is that a bare command found on `PATH` is returned as a
  full path, which starts the same program.

### The 14 re-run timeouts, each named

Kept as their own word: these are `timeout`, not `caught`. None is a slow test. In each, the mutant lets the binary get past the
refusal the test expects, so it goes on to the interactive loop (the terminal's key loop in `tui`, the window's event loop in `gui`)
and the test's `Command::output()` waits for a child that never exits. That is read from `main.rs`, not traced under a debugger.

- `tui` `main.rs` 82:5 (`endpoint_answers` returns `Ok(...)` in five forms) and `gui` `main.rs` 84:5 (the same five): a wrong
  `--endpoint` is accepted, the run goes on to the loop.
- `tui` `main.rs` 112:19 (`NotFound` guard forced `true`) and 112:28 (`==` to `!=`), `gui` `main.rs` 181:19 and 181:28: the refusal of an unreadable
  config file is skipped (a directory as the config file, or a missing file refused), so the run goes on to the loop.

The earlier timeouts, by contrast, are infinite loops in the mutant: `web` `guard.rs` 59:19 and 63:11, `scan` `rust.rs` 157:16
(next section). `scan` `lsp.rs` 124:32 is a wait that no longer ends at its deadline.

### Timeouts (justified, not killed)

- `scan` `rust.rs` 157:16 (`+=` to `*=` in `skip_ws`): the cursor stays at zero, the loop never ends, and the run is stopped by the
  timeout. A hang is a failure the tests do detect.
- `scan` `lsp.rs` 124:32 (`||` to `&&` in the wait for the server): the wait no longer ends at the deadline, so the call hangs until the
  timeout.

### Not killed here, named with the reason

- `scan` `lsp.rs` 124:54, 124:65, 135:9: the position arithmetic of the grace period and the server's shutdown need a running language
  server; `tests/real_rust_analyzer.rs` and the Python and TypeScript ones run only where one is installed. Not run here.
- `tui` `lib.rs` 242:9 (`tick` does nothing) and 687:70 (`ticks % 4` to `/`): left in PR 2 and killed in PR 4 (below): the app stays on
  the copying screen until the caller hands back the result, so a test holds it still and ticks it.
- `tui` `lib.rs` 633:13 and `gui` `lib.rs` 876:13 (the `Url` endpoint hint): no backend in this build has a URL endpoint.
- `tui` `lib.rs` 780:59 (`+` to `*` in a layout height) and `gui` `lib.rs` 600:48, 703:48 (height arithmetic): a layout size, drawn the
  same in a test terminal of the sizes used.
- `tui` `main.rs` 72:5, 125:8, 125:35, 125:38 and `gui` `main.rs` 74:5, 125:9, 193:8, 193:35, 193:38, 253:13 (the write, the needs
  check, the window's `ui`, the native-options `renderer`): these run only once a terminal or window is open.
- `gui` `lib.rs` 354:32 (`!f.editable` to `f.editable`, the secret guard in `BeginEdit`): the Edit button is disabled for a secret, so only a
  double click on the row reaches it. Three tries to make `egui_kittest` (0.38) deliver a double click, each with raw `egui` events sent by
  `Harness::event` to the centre of the row after a single click had selected it: (1) `PointerMoved`, then two `PointerButton` press and release
  pairs, all in one frame; (2) the same with a `step()` after each pair; (3) the same with a `step()` after `PointerMoved` too. None made the
  message "comes only from its environment variable" appear, so no test here reaches it. A way to send a double click would also let 608:70 be tested.
- `gui` `lib.rs` 608:70 (the selected row's highlight): the harness here gives no selected-state check on a row. 318:37, 639:16, 675:9
  and 780:27 were left in PR 2 and are killed in PR 3 (below).

## Workspace members, PR 3 (2026-12-17: gui next pass)

Re-run of the four `gui` survivors the new tests reach, `--jobs 1`, own target directory (see "How the runs were made"): 4 caught.

### Killed (tests added)

- `lib.rs` 318:37 (`&&` to `||` in the quit chord): Command-Q quits and a plain Q does not (`tests/mutation_pass_keys.rs`).
- `lib.rs` 639:16 (`!` deleted before the choices test in the detail pane): "Choices: info, debug" shows for an enum and no
  "Choices:" line shows for an integer.
- `lib.rs` 675:9 (`scanning_ui` returns at once): the Scanning screen names the directory and says that closing the window abandons
  the scan (`tests/mutation_pass.rs`).
- `lib.rs` 780:27 (`&&` to `||` in the edit box): leaving the box with `Tab` does not stage the value, and `Enter` in the box does.

### Left in `configurant-gui` (13 of the 17 of PR 2), each with its reason

- `lib.rs` 354:32: the guard behind the `Edit` button, which is disabled for a secret, so the window cannot reach it; the disabled
  button is tested.
- `lib.rs` 600:48 (two mutants) and 703:48 (two mutants): a scroll area's maximum height, `available - 170`; a layout size the test
  window does not tell apart.
- `lib.rs` 608:70: the selected row's highlight; no selected-state check on a row in this harness.
- `lib.rs` 876:13: the `Url` endpoint hint; no backend in this build has a URL endpoint.
- `main.rs` 74:5, 125:9, 193:8, 193:35, 193:38, 253:13: the write path, the window's `ui`, the needs check and the `renderer` option run
  only once a window is open.

## Workspace members, PR 4 (2026-12-18: the root files not yet mutated, and the reachable leftovers)

Every run `cargo mutants 27.1 --all-features --jobs 1 --timeout-multiplier 3`, one file per run, a target directory of its own (see
"How the runs were made"). "Proof" is a re-run of only the named survivors after the tests below were added.

| File | Mutants | Missed | Caught | Unviable | Killed (proof run) | Named, not killed |
| --- | ---: | ---: | ---: | ---: | --- | ---: |
| `src/exec/run.rs` | 87 | 26 | 55 | 6 | 20 of 20 re-run | 6 |
| `src/exec.rs` | 55 | 5 | 45 | 5 | 5 of 5 | 0 |
| `src/persistant/transfer.rs` | 54 | 6 | 33 | 15 | 6 of 6 | 0 |
| `src/wizard.rs` | 48 | 7 | 29 | 12 | 6 of 6 | 1 |
| `src/view.rs` | 9 | 0 | 5 | 4 | none missed | 0 |
| `src/project.rs` | 31 | 9 | 21 | 1 | 9 of 9 | 0 |
| `src/value.rs` | 32 | 3 | 25 | 4 | 2 of 2 | 1 |
| `src/json_schema.rs` | 71 | 20 | 41 | 10 | 15 of 21 re-run, then 66:30 alone | 5 |

`exec/run.rs`: 26 missed, of which 20 are killed (the trait defaults a host that implements only `secret` gets, `Secret`'s `Debug`,
every `Failure` and `RunError` sentence, `Report::ok` over a run that stopped early, an unreadable state file, undo of a path already
gone, an undo that points at another directory or file, the file and command checks, a directory or file in a step's way, the
executor's `Debug`) in `tests/mutation_pass_root_exec_run.rs`, and the six named below were left out of the re-run.
`exec.rs`: the inline limit, the mode bound, every `Problem` sentence, `SecretRef`'s `Debug` and the Windows mode note
(`tests/mutation_pass_root_exec.rs`). `persistant/transfer.rs`: a transfer end's `Debug` (kind, never the address), the page size's floor,
a job's two ids (`tests/mutation_pass_root_persistant_transfer.rs`). `wizard.rs`: resume keeps each known step once, an edit that hides
the current step moves on, a step reached earlier but ahead is still to do, the review can go back (`tests/mutation_pass_root_wizard.rs`).
`project.rs`: the format names and their parse, which `env` names are usable, a control character, the source note
(`tests/mutation_pass_root_project.rs`). `value.rs`: an integer reads as a float, and a deserialize error that quotes no secret stays
readable while one that would is withheld (`tests/mutation_pass_root_value.rs`). `json_schema.rs`: the printer's layout, every type and
default, the control-character escape (`tests/mutation_pass_root_json_schema.rs`).

### Also killed in PR 4

- `web` `page.rs` 218:30 (`!r.actions.is_empty()`): a registered module whose change plans a follow-up step makes the review list it as
  "not done" (`crates/configurant-web/tests/web.rs`); 1 mutant, 1 caught.
- `tui` `lib.rs` 242:9 and 687:70 (the copy spinner): `tests/mutation_pass_spinner.rs`; 3 mutants, 3 caught.

### Not killed, named with the reason

- `exec/run.rs` 437:23 (the `NotFound` guard forced `true`, in `remove`): needs a metadata error that is not `NotFound`, which this host
  does not give for a path inside a root it made. Handled in PR 6, run on Linux.
- `exec/run.rs` 555:30 (the symlink guard in a file step): a symlink needs a privilege here; `known_bad_exec_run.rs` has the symlink test
  and CI runs it on Linux and macOS. Handled in PR 6, run on Linux.
- `exec/run.rs` 638:9 (`implicit_verify` returns `Ok`): it reads back the bytes the step just wrote; no test can change them in between.
- `exec/run.rs` 697:5 and 701:39 (`set_mode`, three mutants): `#[cfg(unix)]`; this host is Windows. The owner-only secret file test runs
  in CI on Linux. Handled in PR 6, run on Linux.
- `wizard.rs` 288:86 (`<` to `<=` in the step list): equivalent. The one index where they differ, `i == c`, is the arm above it
  ("current").
- `value.rs` 217:30 (`-` to `/` when stripping the quotes of a `Debug` form): the form gains the closing quote, which every message
  serde produces supplies; no message here quotes the escaped form without it.
- `json_schema.rs` 60:43 (`depth + 1` to `-` or `*` when an array writes an item) and 125:9, 126:9 (`type_name`'s `Table` and `Map`
  arms), 151:28 (`!d.choices.is_empty()` forced `true`): an array holds only text in this export, so the depth of a nested item is never
  shown; the schema refuses a `[[value]]` of type table or map, and an enum with no choices, before the export runs.
- `scan` `lsp.rs` 124:54, 124:65, 135:9: the grace period and the server's shutdown need a running language server.
- `scan` `rust.rs` 172:55 and `main.rs` 77:23: equivalent (above). `rust.rs` 157:16 and `lsp.rs` 124:32: timeouts (above).

## Workspace members, PR 5 (2026-12-18: the leftovers of the window and the terminal)

Proof reruns, `--jobs 1`, one target directory per run, `--timeout-multiplier 3`.

### Killed (tests added)

- `gui` `lib.rs` 600:48 and 703:48 (`-` to `/` in the scroll height of the value list and of the proposal list): with 40 rows in a
  380 px window the list must still show 8 (10 unmutated) and 7 (9 unmutated) rows above the buttons, and the buttons stay in the window
  (`crates/configurant-gui/tests/mutation_pass_layout.rs`). 4 mutants, 4 caught.
- `tui` `lib.rs` 780:59 (`header.len() + 1` to `* 1`, the spacer row between the proposal header and the list): the row above the
  list is blank and the header is the row before it (`crates/configurant-tui/tests/mutation_pass_scan.rs`). 2 mutants, 2 caught.

### Not killed, named with the reason

- `gui` `main.rs` 253:13 (the `renderer` field of `eframe::NativeOptions` deleted): the options are built only in `main`, which opens a
  window; a missed mutant of the proof run, no test can read them.
- `gui` `lib.rs` 354:32 (`!f.editable` to `f.editable`, the secret guard in `BeginEdit`): the Edit button is disabled for a secret, so only a
  double click on the row reaches it. A double click built from raw pointer events in `egui_kittest` did not register as one (three
  attempts, the editor test and the message query both stayed empty), so no test here reaches it.
- `gui` `lib.rs` 876:13 and `tui` `lib.rs` 633:13 (the hint for a URL endpoint): this build's backends are the registry only; a URL
  backend (postgres, redis) is not compiled into the test builds, so `endpoint_spec` never returns `Url` there.
- `gui` `lib.rs` 608:70 (the selected row's highlight), `gui` `main.rs` 74:5, 125:9, 193:8, 193:35, 193:38 and `tui` `main.rs` 72:5, 125:8,
  125:35, 125:38 (`write`, `endpoint_answers` and `main`'s flag checks): they run only from the binary, which takes over the screen
  or opens a window; the binary tests in `tests/binary.rs` cover the flags that fail before that point. Moving them into the library
  would change shipped code, so they wait on a decision.
- `scan` `lsp.rs` 124:54, 124:65, 135:9 (the grace period and the shutdown of a language server): they need a running server.
  `rust.rs` 172:55 and `main.rs` 77:23: equivalent (above). `rust.rs` 157:16 and `lsp.rs` 124:32: timeouts (above).

## Workspace members, PR 6 (2026-12-19: the unix-only mutants, run on Linux)

The mutants a Windows host cannot reach were run on Linux: WSL Ubuntu-24.04 on the same laptop, `cargo-mutants` installed under its own
root (`~/configurant-tools`), one target directory per run, `--jobs 1 --timeout-multiplier 3`, from the checkout at `9d3a932`.

- `configurant-secrets` `src/file.rs` (the whole file, the `#[cfg(unix)]` mode code included): 39 mutants, 35 caught, 4 unviable,
  0 missed. The baseline passes on Linux. No test was needed.
- `configurant` `src/exec/run.rs` 437:23, 555:30, 697:5 and 701:39 (7 mutants): 5 caught by the existing tests; 2 survived (437:23
  and 697:5) and are now killed by `tests/mutation_pass_unix.rs` (`#![cfg(unix)]`): a file and a directory get exactly the mode the step
  asks for (0640, 0750); an undo of a file under a path that is now a regular file fails with an I/O error instead of reporting the file
  gone. Proof rerun on Linux with a pattern that matched 3 mutants (the two and one more): 3 caught. CI runs the file on Linux and macOS.

## Workspace members, PR 9 (2026-12-19: the start-up helpers moved into a public `launch` module)

`write`, `endpoint_answers` and the PersistAnt module built from the flags moved out of the `tui` and `gui` `main.rs` files into
`configurant_tui::launch` and `configurant_gui::launch` (a pure move, in its own commit: the existing tests passed unchanged before
any test was added). The `main.rs` mutants they carried (`tui` 72:5, 125:8, 125:35, 125:38; `gui` 74:5, 125:9, 193:8, 193:35, 193:38)
are now mutants of `launch.rs`, which `tests/mutation_pass_launch.rs` in each crate pins: a new file is written without a backup, an
existing file is saved to `<file>.bak` first and a taken backup refuses the write, text that does not parse writes nothing; an
`--endpoint` without `=`, for a backend this build does not offer, or with an answer the backend refuses (never echoed) is an error, a
good answer is kept, a bad one after a good one is still refused; needs that ask for something (required or only an order) are applied
to the module and an empty `Needs` leaves it permissive.

Proof runs, `--jobs 1`, one target directory per run, `--timeout-multiplier 3`, on the whole of `launch.rs` of each crate: 10 mutants
each, 5 caught and 5 timed out. The five are the replacements of the whole of `endpoint_answers`: the full package run reaches the binary
tests that give `--endpoint` a bad answer, and with the check removed the binary starts its real screen and waits, so the run stops at the
timeout. Rerun of those five with only the launch tests (`-- --test mutation_pass_launch`, which fail at once): 5 of 5 caught in each crate.

Not killed, still in `main.rs`: `gui` `main.rs` 253:13 (the `renderer` field of `eframe::NativeOptions`: only a window reads it), and
the loops and the screen set-up of both binaries.

## Workspace members, PR 10 (2026-12-19: the language-server grace, with a real server)

`rust-analyzer` is installed here and in CI (`ci.yml` adds the `rust-analyzer` and `rust-src` components), so the `scan` mutants that
needed a running server could be run. `crates/configurant-scan/tests/mutation_pass_lsp.rs` asks a real server for a name it resolves
(`std::env::var`, which makes the server count as ready) and then for a position inside a string literal, which has nothing to resolve:
the miss must come back as `None` after the short grace (at least 2 s) and not at once, and well before the 300 s wait it was given.

Proof run on `lsp.rs` lines 124 and 135 (`--jobs 1`, own target directory, `--timeout-multiplier 3`): 7 mutants, 4 caught, 1 unviable,
1 timed out, 1 missed. The caught ones include 124:54 and 124:65 (the grace test of `now >= started + READY_GRACE`). 124:32 (`||` to
`&&`, so a miss never ends before the whole wait) times out: the run is stopped at the mutant's timeout, which is how a hang that the
test would otherwise fail on is seen.

Not killed: `lsp.rs` 135:9 (`Drop::drop` replaced by `()`, the server's shutdown): the server stops either way when its pipes close, and a
test cannot tell the two apart without counting this machine's `rust-analyzer` processes, which other lanes also start. Named, not
tested.

## Workspace members, PR 11 (2026-12-19: transfer `--prefer`, public items)

`configurant transfer --prefer` had no binary test (only `--require`). `tests/known_bad_transfer_cli.rs` cases 8 to 12 drive it: a preference
the target has, one no backend has (the copy still completes), several, a malformed one (refused naming it, nothing copied, source unchanged),
and a preference against a requirement (`--prefer` on an unknown capability succeeds, `--require` fails). Mutants of `main.rs` 340-359
and `persistant.rs` 100-139 run against that file alone (`--jobs 1`): 8 mutants, 3 unviable (among them `provider_needs` replaced by
`Ok(Default::default())`, the one function the preference goes through), 5 missed, none on the preference path: `try_list_choices`
(103:9), `Module::name` (135:9, two) and `Module::list_choices` (139:9) belong to the form's choice list, which other test files
cover (PR 4), and `json_schema.rs` 300:17 is PR 4's. A mutant that drops `.prefer(...)` is not generated (a method call in a chain),
so what pins the preference is the test of the outcomes, not a mutant.

Public items no test or example names. By bare name over `src/` (263 `pub fn`, `struct`, `enum`, `const`, `trait` and `type`), against `tests/`,
`examples/`, `crates/*/tests`, the README and `docs/`: 28 are named nowhere. `tests/public_items.rs` now names and checks `ORDER_WITH_SOURCES`,
`SCHEMA_VERSION` (and that version 2 is refused), `Level::ALL` (six levels, rising) and `ExplainLine` (an explain chain lists the default and the
environment, the environment winning), and the audit's four named functions: `ValueDef::section_title`, `Value::type_of`, `Value::from_toml`, and
`TransferJob::run_with_progress` (in `known_bad_transfer.rs`). `NOT_COPIED` is checked through its text in the transfer report ("leases").
The other 23 are types that tests reach only through a value an API returns, reading its fields without writing the type's name, so the grep
cannot see them and nothing is left to test by name: `FromValue`, `Field`, `Change`, `EditError`, `StepDescription`, `KeyCheckError`,
`ModuleError`, `Var`, `HostSupplied`, `Migration`, `Op`, `TableDef`, `MapDef`, `When`, `ChoiceView`, `ChangeView`, `ActionView`, `ReviewView`,
`SectionView`, `FileOnlyView`, `Refusal`, `StepView`, `StepReport`. This is weak evidence either way (a name in a test is not coverage): the
mutation passes of PR 2 to PR 9 are the coverage evidence for their code.


## Workspace members, PR 12 (2026-12-20: the shutdown of the language server)

`scan` `lsp.rs` 135:9 (`Drop::drop` replaced by `()`, the server's shutdown) was the leftover `scan` mutant. `lsp-bridge` 0.4.7 sends `shutdown` and `exit` when a
ready server is stopped, so a test can now see the request: a fake language server for Node records `shutdown` in a file, and
`dropping_the_resolver_asks_the_server_to_shut_down` drops an `LspResolver` and reads the file. With the code as it is, the file holds one `shutdown` line;
with the body replaced by `()`, it is empty and the test fails on that assertion (both runs through the build slot, `--all-features`). The mutant is killed,
and `scan` now needs `lsp-bridge` 0.4.7 or later.

`gui` `lib.rs` 354:32 and 608:70 stay as named survivors for the reason in PR 8: the egui double click was tried three ways and does not land without a window.


## Root crate, PR 13 (2026-12-21: `edit`, `migrate`, `modules/logging`, `error`, `keycheck`, `schema_edit`)

Six files of the root crate had no mutation pass. Each ran with `--all-features --jobs 1 --timeout-multiplier 3`.

| File | Mutants | Caught | Killed by a new test | Survivors | Unviable |
| --- | --- | --- | --- | --- | --- |
| `src/edit.rs` | 52 | 40 | 1 | 1 | 10 |
| `src/migrate.rs` | 89 | 81 | 2 | 0 | 6 |
| `src/modules/logging.rs` | 51 | 42 | 1 | 0 | 8 |
| `src/error.rs` | 9 | 8 | 1 | 0 | 0 |
| `src/keycheck.rs` | 54 | 52 | 1 | 1 | 0 |
| `src/schema_edit.rs` | 7 | 4 | 1 | 0 | 2 |

Each missed mutant has a test that passes on the code as it is and fails with the mutant applied (run through the build slot, in a copy of the tree):

- `edit.rs` 475:9 (`Confirmed::changes` returning an empty slice): `a_confirmation_lists_the_changes_in_schema_order` fails with `changes.len()` 0 against 2.
- `migrate.rs` 181:18 (`>` to `<` in `migrate_mount_back`): `carrying_a_mount_back_refuses_a_file_newer_than_the_mount` fails; 351:13 (`==` to `!=` in `finish`): `a_step_without_operations_still_writes_the_new_version` fails with `config_version` 1 against 2.
- `modules/logging.rs` 161:9 (the `information` arm): `the_word_information_suggests_the_info_level`.
- `error.rs` 256:18 (`>` to `<` in `Errors`'s `Display`): `the_errors_of_one_load_are_one_per_line`.
- `keycheck.rs` 134:23 (`+=` to `*=` in `check_dir`): `a_directory_check_adds_up_the_calls_of_every_file`.
- `schema_edit.rs` 97:8 (the `!` before `choices.is_empty()`): `a_value_added_without_choices_has_no_choices_line_and_one_with_choices_has_them`.

The last four are in `tests/mutation_pass_root_pass13.rs`.

Two survivors are equivalent mutants:

- `edit.rs` 413:19 (the `NotFound` guard in `save_with_backup` replaced by `true`): any other error reading the file's metadata also stops the save, because the temporary file beside it cannot be created either. The refusal is the same; only the operating system's error text differs.
- `keycheck.rs` 74:59 (`i + 1` to `i * 1` when recording where lines start): a line then starts at its newline character instead of just after it. A `.` is never the newline, so the line number of every call and the text tested for `//` are unchanged.

## Root crate, PR 14 (2026-12-25: `module`, `main`, `lib`, `persistant`, `schema`)

The five remaining root files had no mutation pass. `src/module.rs` ran on its own and the other four in one run, each with `--all-features --jobs 1 --timeout-multiplier 3`, on commit 573a8d3 (`origin/main` when they started).

| File | Mutants | Caught | Killed by a new test | Survivors | Unviable | Timeout |
| --- | --- | --- | --- | --- | --- | --- |
| `src/module.rs` | 26 | 16 | 5 | 3 | 2 | 0 |
| `src/main.rs` | 19 | 13 | 4 | 0 | 2 | 0 |
| `src/lib.rs` | 7 | 7 | 0 | 0 | 0 | 0 |
| `src/persistant.rs` | 17 | 14 | 0 | 0 | 3 | 0 |
| `src/schema.rs` | 142 | 117 | 0 | 0 | 24 | 1 |

The four-file run: 185 mutants, 151 caught, 29 unviable, 4 missed, 1 timeout. The timeout is `schema.rs` 824:19 (`+=` to `*=` in `effective_steps`): the section-id numbering never advances, the loop does not end, and `colliding_section_titles_get_numbered_step_ids` catches it as a hang.

Each missed mutant has a test that passes on the code as it is and fails with the mutant applied (run through the build slot, in a copy of the tree):

- `module.rs` 119:9 (`validate_all` returning a vector with an entry, four variants): `a_module_without_a_cross_key_rule_reports_no_key_at_fault` fails; 234:87 (the `a != b` guard in `ChoiceList::on_change` replaced by `true`): `a_choice_list_plans_nothing_for_a_value_that_did_not_change` fails. Both are in `tests/mutation_pass_root_module.rs`.
- `main.rs` 160:26 (`!=` to `==`), 163:25 and 164:25 (the `Copy` and `Verify` arms deleted): `a_transfer_says_when_it_copies_and_when_it_checks_the_copy` fails; 230:44 (`&&` to `||` in `load_schema_with`): `a_mount_with_an_empty_name_or_an_empty_file_is_not_name_equals_file` fails. Both are in `tests/mutation_pass_root_main.rs`.

Three survivors in `module.rs` are equivalent mutants (reasoned, not proven):

- 97:9 (`interface_version` returning 1): the trait default already returns `MIN_INTERFACE_VERSION`, which is 1.
- 119:9 with `vec![]` (`validate_all` returning an empty vector): the original body is `Vec::new()`.
- 125:9 (`on_change` returning `Default::default()`): the original body is `Plan::default()`.

After the tests: the rerun of `src/module.rs` on commit d11fdff (the tests of this file on it) lists 26 mutants: 21 caught, 3 missed (97:9, 119:9 with `vec![]`, 125:9, the three equivalent ones above), 2 unviable.

After the tests: the rerun of `src/main.rs` on commit adb544b lists 19 mutants: 17 caught, 0 missed, 2 unviable.

## Scan language-server resolver, `crates/configurant-scan/src/lsp.rs`

Run on `be6c7f2` (the file's code changed last in the `start_reason` hint of #170 and #171). 16 mutants: 12 caught, 0 missed, 1 timeout, 3 unviable. After the tests: rerun listed 16, caught 12, missed 0; there is nothing to add to the tests.

The one timeout is `lsp.rs` 137:32 (`||` to `&&` in the deadline test of `LspResolver::definition`). With it, a server that never answers is never given up on: the loop passes its deadline and sleeps again forever. The tests detect it only by hitting the time limit, so it is the "mutant itself loops forever" kind and needs no test.

## Secret crates, `crates/configurant-secretant` and `crates/configurant-secrets/src/lib.rs`

Run on `0f06f0f` (code as on `3309ea9`). `configurant-secretant`: 17 mutants, 14 caught, 0 missed, 3 unviable. `configurant-secrets`
`src/lib.rs`: 30 mutants, 25 caught, 3 missed, 2 unviable. The three are equivalent, so there is nothing to add to the tests:

- `lib.rs` 88:9, `SecretSource::interface_version` replaced with `1`: the default returns `SOURCE_INTERFACE_VERSION`, which is 1.
- `lib.rs` 281:44 (`&&` to `||`) and 283:16 (`!` deleted), the malformed-`source` arm of `resolve`: a `Schema` with a malformed
  `source` cannot be built. `check_def` refuses it when the schema is parsed and the values of a `Schema` are private, so the arm is
  not reached through the public interface (a reading of the code, not a proof).

## Web wizard, `crates/configurant-web`

Run on `d874f36` (code as on `3309ea9`): 166 mutants, 145 caught, 5 missed, 2 timeouts, 14 unviable.

Three of the five are now killed, by two tests in `tests/web.rs` and one in `src/lib.rs`. The rerun of `lib.rs` 183, `actor.rs` 189 and
`page.rs` 136 with them matched 7 mutants and caught all 7.

The other two are equivalent:

- `guard.rs` 58:62 (`|` to `^` in `percent_decode`): the left side is a hex digit shifted up four bits and the right side is below 16,
  so no bit is set on both.
- `page.rs` 124:17 (`||` to `&&` in `field_html`): a field is editable exactly when it is not secret (`edit.rs`), so `secret` and
  `!editable` are always equal.

The two timeouts, `guard.rs` 59:19 and 63:11, change the index step of `percent_decode`, so its loop does not end. They need no test.
