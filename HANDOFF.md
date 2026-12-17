# configurant HANDOFF (rewritten 2026-12-16)

## NEXT (pm-ants audit-rows, TASK mutation-other-6; do NOT soft-stop)
main = c66759c (0.14.2). Root crate mutation record DONE (docs/MUTATION.md, PRs 149 and 151).
1. MEMBER PR 1 (worktree `../configurant-wt-kill3`, branch lane/mutation-members-1, UNCOMMITTED): kill tests for secrets (tests/mutation_pass.rs), secretant (TimedOut), web (guard.rs mod `mutation_pass`; tests/web.rs: post size, css, back/goto, buttons, touch/idle) + the GOV-010 fix (one `allow` in helper `make_writable`, tests/known_bad_atomic_save.rs). Tests: m1.log (secrets/secretant/atomic_save: fixed once), m2.log (web+secrets rerun). TODO: green, then prove with `cargo mutants --re` on the survivors (lists: configurant-cr052/mem-configurant-{secrets,secretant,web}/mutants.out/missed.txt+timeout.txt, minus the equivalents below), docs/MUTATION.md members section, ONE fragment `changelog.d/<topic>.md`, fmt, spdx, workspace test (`npm ci --ignore-scripts` in crates/configurant-scan/tests/node), PR, READY to pm-assist cc pm-ants.
   Equivalent/judged: secrets lib.rs 88 interface_version->1 (const is 1); 281:44 and 283:16 (schema parser rejects a bad `source`, resolve's check is defensive); secrets file.rs 88 and 113 need unix-only tests (cannot run on this Windows host: say so); web guard.rs 58:62 `|`->`^` (disjoint nibbles); web lib.rs 183 `30*60`->`+` (not observable in test time); web timeouts = hangs (justify). NOT yet killed: web page.rs field_html 124/136, review 211/218, actor.rs 189.
1b. PR 152 OPEN (lane/mutation-members-1; READY sent 12-17 10:58Z). pm-ants TASK 152-read: (1) name each web timeout by file/line + why in docs/MUTATION.md: mechanism = most are tests awaiting `web.finished()` (30-min idle default) that never ends when the confirm cannot reach the wizard; percent_decode 59:19/63:11 are real loop hangs in the mutant. In wt-kill3 UNCOMMITTED: tests/web.rs + api.rs `finished_soon` (20 s bound); m4.log = web tests, kill-mut-m-web3.log = rerun of the 13 non-percent timeouts (expect caught now); then commit+push to 152 with the doc table per timeout. (2) secrets file.rs unix-only 4 mutants: write `not run here; CI ubuntu ran the tests, not the mutants`, never `caught` without a run. (3) PR 2 = tui, gui, scan survivors, secret-printing ones first.
2. (scan rerun DONE 12-17: 259 mutants, 201 caught, 36 missed, 2 timeout, 20 unviable; list in mem-configurant-scan/mutants.out/missed.txt) MEMBER PR 2: tui (47 missed) + gui (35 missed, 1 timeout) + scan (rerun running, worktree `../configurant-wt-mut2`, branch lane/mutants-members, remove it when done): survivors in mem-configurant-{tui,gui,scan}/mutants.out. Shared shapes: main.rs fail/write/endpoint_answers/main, scan_ui Debug/run/header, key and draw arms. Kill, rerun alone to prove, per-member sections in docs/MUTATION.md.
3. Repeat nothing else: README registry trial done (PR 151).
WAIT: workspace test for PR 1 (configurant-cr052/pr1-ws.log, ends `exit=`; re-queued in a normal slot 12-17 10:00Z) | check: tail -2 C:/Users/cires/AppData/Local/Temp/claude/s/173949677618/scratchpad/configurant-cr052/pr1-ws.log | wake: 2026-12-17T13:00:00Z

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
