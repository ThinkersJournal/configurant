# configurant HANDOFF (rewritten 2026-12-16)

## NEXT (pm-ants TASK audit-running: own candidates now, audit answer with more rows follows; do NOT soft-stop)
main = 7baaca2 (0.14.6). All mutation rows merged (#149 #151 #152 #153 #154); leftovers named in docs/MUTATION.md (tui 8, gui 13, scan 8, web 1).
1. Leftovers PR 1 in worktree `../configurant-wt-web2` (branch lane/mutation-leftovers-1, off 7baaca2), ONE grouped PR, nothing committed yet: web page.rs 218 test DONE (caught); Cargo.lock/floors DONE; root-file mutation tests in progress (PROGRESS below); then tui 8 and scan 8 reachable leftovers (docs/MUTATION.md), MUTATION.md section, ONE fragment changelog.d/mutation-leftovers-1.md (kind: Tests), fmt, spdx, full workspace test (87 binaries; scan needs npm ci in the worktree: done), PR, READY to pm-assist cc pm-ants. Asserts: fixed sentences only (CodeQL).
1b. pm-ants TASK configurant-queue (audit file .lane-state/no-work-audits/configurant-2026-12-18.md), ONE grouped PR on this branch: row 1 lock refresh (persistant 0.30.20, toml_edit 0.25.22; floors in 3 manifests; PR text 'refresh Cargo.lock (serde, serde_json)') DONE; row 2 web 218 DONE; row 3 root files (jobs 1, own target dir, named survivors in MUTATION.md) mostly DONE; row 4 tui/scan leftovers in progress; row 5 DONE. The PM publishes to crates.io, not me.
UPDATE 13:15Z: FULL workspace test passed (pr5-ws.log: 95 binaries, 640 passed, 0 failed). json_schema r7: 21 re-run, 15 caught, 6 missed: 60:43 x2, 125:9, 126:9, 151:28 NAMED (unreachable) and 66:30 (empty object) got a test (tests/mutation_pass_root_json_schema.rs, 4th test): chain8.sh (mine; t23 test then kill-mut-r8 = 66:30 alone, target kill13; chain8.done). Written in ../configurant-wt-web2, UNCOMMITTED: docs/MUTATION.md 'Workspace members, PR 4' section + old tui 242/687 bullet updated, changelog.d/mutation-leftovers-1.md. If r8 caught 66:30: fmt, spdx, git add -A, commit with trailers, git fetch, rebase onto origin/main, copy this HANDOFF over the worktree's, push lane/mutation-leftovers-1, ONE PR (body ends '— lane: configurant' + Claude attribution), READY to pm-assist cc pm-ants, STATUS. If 66:30 missed: move it into the named list in MUTATION.md (and fix the table counts: json_schema killed 15 of 21, named 6) before committing.
PROGRESS 12-18 09:40Z: PROVEN caught (jobs 1, own target dirs): exec/run.rs r1 20/20, exec.rs r2 5/5, persistant/transfer.rs r3 6/6, wizard.rs r4 6/6 (288:86 `<`->`<=` equivalent: i==c is the earlier 'current' arm); view clean (9 mutants). Tests pass: exec 5, exec_run 14, transfer 3, wizard 4. FLAKE (fix in fragment): tests' root() reused a temp dir by process id (StateMismatch / AlreadyExists); remove_dir_all first in known_bad_exec.rs, known_bad_exec_run.rs, known_bad_exec_undo.rs, mutation_pass_root_exec_run.rs. Written: tests/mutation_pass_root_project.rs (4, kills the 9 project.rs survivors) and mutation_pass_root_value.rs (2, kills 196:9 and 227:13). chain6.sh (mine, do not stop; chain6.done): t20 tests -> kill-mut-r5 (project 9) -> kill-mut-r6 (value 2) -> root3-json_schema (whole file; its baseline had hit the flake). NAME in MUTATION.md, not killable: value.rs 217:30 (`-`->`/`: the form gains the closing quote, which every serde message supplies; no message here quotes the escaped form without it), run.rs 437:23 guard->true (needs a non-NotFound metadata error), 555:30 symlink guard (privilege), 638 implicit_verify (read-back of bytes just written), 697/701 set_mode (cfg(unix)).
WAIT: chain8.done | check: ls C:/Users/cires/AppData/Local/Temp/claude/s/173949677618/scratchpad/configurant-cr052/chain8.done | wake: 2026-12-18T09:00:00Z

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
