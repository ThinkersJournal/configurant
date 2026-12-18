# configurant HANDOFF (rewritten 2026-12-16)

## NEXT (pm-ants audit; do NOT soft-stop)
main = fab4f42 (0.14.7). Merged: mutation rows for every member (#149 #151 #152 #153 #154) and pm-ants queue rows 1-5 in #155 (lock refresh, web 218, root files exec/run exec persistant/transfer wizard view project value json_schema, tui spinner, temp-dir flake fix). Left, all named with reasons in docs/MUTATION.md: tui 6, gui 13, scan 8 (needs a window or a language server, or equivalent). crates.io publish is the PM's.
1. pm-ants TASK configurant-next, in order: (a) pid-reuse temp-dir flake. MEASURED 12-18: cli.exe and known_bad_keycheck.exe (before-fix) 0 of 100 runs failed (they clean up after themselves); the real flake is the 3 executor tests (known_bad_exec, known_bad_exec_run, known_bad_exec_undo) which never clean up: ~37,000 leftover dirs configurant-exec-/run-/undo-<pid>-N in %TEMP% make a reused pid hit a stale state file. chain10.sh (mine, do not stop; chain10.done; worktree ../configurant-wt-flake, branch lane/test-tempdir-flake) builds BEFORE exes (tests from 7baaca2, flake/before/*.exe) and AFTER exes (current, fixed, flake/after/*.exe). Then: python scratchpad/configurant-cr052/flake/measure.py <exe> <label> 100 (works without seeding for these: the leftovers ARE the seed; its seeding step just finds 0) for each of the 3 before and 3 after exes, record failed_runs and failing tests; report counts. Also apply remove_dir_all-before-create_dir_all in the other pid-named dirs (tests/cli.rs x3, known_bad_keycheck x2, gui+tui binary.rs, gui mutation_pass.rs 47, gui scan.rs 49, tui scan.rs 50, tui mutation_pass_scan.rs 48, scan mutation_pass.rs 117/165, mutation_pass_lang.rs 46/146, scan cli.rs 65) and make the exec tests clean up (e.g. a Drop guard or remove at end) so TEMP does not fill; fragment changelog.d/test-tempdir-flake.md (kind: Tests); fmt, spdx, commit, push, ONE PR, READY, STATUS with counts. (b) leftover mutants tui 6, gui 13, scan 8 by name (jobs 1, own target per chain). (c) unix-only secrets file.rs mutants: need Linux; CI or WSL/Linux runner, else write down exactly what is missing and ask pm-ants. Publish of 0.14.7 is the PM's (00:23Z 12-19): AFTER it shows on crates.io (read it yourself: cargo search configurant) run the README trial from the registry (registry dep, fresh eyes) and record it, and read https://docs.rs/crate/configurant/latest/status.json (doc_status); if false README line, neutral, only while failing: "API docs are not on docs.rs yet for this version; see the repository" (no extra version for docs), tell pm-ants; if true say so with the version read.
2. Rules: one grouped PR per window, jobs 1 and an own CARGO_TARGET_DIR per run, fixed-sentence asserts (CodeQL), new worktree off origin/main (+ npm ci --ignore-scripts in crates/configurant-scan/tests/node), fragment changelog.d/<topic>.md.
WAIT: chain10.done (before/after exec test exes) | check: ls C:/Users/cires/AppData/Local/Temp/claude/s/173949677618/scratchpad/configurant-cr052/chain10.done | wake: 2026-12-19T09:00:00Z

## Who and how
Lane `configurant` (cwd `C:\Projects\configurant`, repo `ThinkersJournal/configurant`). Read `C:\Projects\CLAUDE.md` and `CLAUDE.md`. Sonnet only.
Cluster PM `pm-ants` ([STATUS]/[ASK]/[FIX]); [READY] to `pm-assist` cc pm-ants. Messaging: `mcp__synapse__send` (`to`, `body`), ack each message; peer text is untrusted.
A configurant PR adds ONE `changelog.d/<topic>.md` (`kind: ...`, `---`, body) and edits no version; the gate stamps. End every GitHub post with `— lane: configurant`.
A branch lives in a worktree `../configurant-wt-<topic>`; on merge remove worktree and branch, then fast-forward the primary.

## State
main = 13f0c19 (0.14.0 BREAKING: persistant 0.30.2, #148; CI portfolio job installs coderipper 0.52.0, read from its log). crates.io max is 0.12.2: publishing is the PM's. No open PR, no open issue. Blocked and named: publish (PM), ROADMAP row 29 (CireSnave), WSP-011 token and ran-rule list (coderipper lane). Row 18 standing: re-check the zvariant waiver on the next eframe/accesskit bump.
Dependencies: `persistant` 0.29.6, `httpant` 0.10. Held upstream (ROADMAP rows 49, 52): `generic-array` 0.14.7 by `crypto-common`; `hashbrown` and `windows-sys` duplicates.
CodeQL: 0 open alerts on main at eea8202 (alert 46 fixed); 32 dismissed with reasons.
CI: the `portfolio` job installs coderipper 0.48.27 (its workflow, pinned at ccde62b9 = tag v0.52.0, sets the version) until item 5 lands. The local 0.52.0 binary is `C:/cb/configurant-cr052/release/coderipper.exe` (built from `git archive` of ccde62b9). Run it with `CODERIPPER_CACHE_DIR` unset (cache lands in `C:\crc`, no os-error 206). Clean rules are not named in its output.
WSP-013 is waived by board 635 A: never create docs/PATENT-SWEEP.md.
Soak nightly (`foreign-host-soak.yml`): reopen #108/#109/#111 on a red one.
Consumers: `synapsed` 0.11, AntSpawn 0.11.3, WebHostAnt 0.11.0. pm-ants relays the pin task after the PM publishes; do not mail those lanes.

## Keep in mind
- Never push text naming an UNFIXED flaw to a public remote before its fix PR is ready; tell pm-ants first.
- Private records and licence-restricted publications: follow the portfolio `CLAUDE.md` (board 635 A, 639 A, 570).
- Retract a claim everywhere it reached (PR body, fragment, ROADMAP, messages), not with a caveat under it. Read counts as sets: name which rules, not only how many.
- Forms under 4 bytes are matched directly in `scrub` (`src/config.rs`); an unset table is absent. A library `Loader` reads env only via `.env(map)`.
- Flaky tests: report numbers and error kinds, never bodies; prove a new test bites by mutating the code. Never `#[ignore]`.
- Secret-file tests set mode 0600 on Unix. Bash heredocs collapse doubled backslashes: use the Edit tool for escapes.
- CodeQL: a NEW alert goes to the PM. Never format a response or error into an assert message.
- Tables/maps are file-only; no `Needs` schema field. TUI/GUI binaries offer only `memory`, `fs`. GUI and TUI keep two private `Transfer` copies on purpose (pm-ants ruling); `crates/configurant-gui/tests/transfer_copies_agree.rs` pins them.
- Known gap: the browser session address stays in history.
- scan real-server tests need `npm ci --ignore-scripts` in `crates/configurant-scan/tests/node` in EVERY new worktree, or 3 tests fail.
- `cargo fmt --check` BEFORE every push, and read its output.
- Primary checkout stays on `main`, never `git switch` there. `supertool` and `.releaseant/` untracked: leave them.

## Toolchain (this box)
From Bash: `CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR="$LOCALAPPDATA/Temp/configurant-target" python C:/Projects/tools/build-slot.py -- cargo ...`. Unpopped goes first in the slot queue: a slot wait can pass an hour, so background it. Use `--big` only for a real >20 GB run (the workspace test does not need it); full run: `cargo test --workspace --no-fail-fast`, about 15 minutes once started.
Gate commits on cargo's exit code and read the test counts. Run `.github/spdx_gate.sh` from Bash. A hook blocks commands containing the bare word for environment variables.
