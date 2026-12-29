# Changelog

## 0.15.10 — mutation pass of the web wizard

`docs/MUTATION.md` records a mutation pass of `configurant-web` (166 mutants) with three new tests: the default idle limit, a settings file that cannot be read is left alone, and a bool whose module offers choices lists them. Dependency floors raised to the newest releases: `httpant` 0.11.1, `secretant` 0.3.13, `tokio` 1.55.1, `thiserror` 2.0.27; the lock file updated. `docs/SECRET-SOURCES.md` 4b proposes, without building it, a permission check for the `file` source on Windows. A test covers two mounts of one schema fragment (load, migrate, carry one back). `docs/FRONT-ENDS.md` records what the command line, terminal and window front ends each do and where they differ. The terminal and window programs show which layer set the selected value (`edit::Field` gains `origin`), and `configurant migrate` gains `--mount-to NAME=VERSION` to carry one mounted fragment back. ROADMAP rows 55 and 56 record the larger front-end gaps.

## 0.15.9 — the README says what `config.value` returns, what `deserialize` does with secrets and unset keys, and what the terminal program does with a bad schema

The README names the return type of `config.value("api.token")`, `Option<ConfigValue>` (`None` when no layer set the key), says that `config.deserialize()` hands a secret to your struct as plain text and that an unset key is a `Deserialize` error naming the missing field, and says the source directory given to `configurant keys` must exist. The `configurant-tui` README says a schema that does not parse or a file that cannot be read prints one line and exits with code 2. The earlier wording of `config.value` ("a `ConfigValue`") was incorrect; it now says `Option<ConfigValue>`. The first snippet's paragraph says what the snippet's inline schema is and names the CI step that runs it (the `cargo test` step of the `build-test` job). `tests/known_bad_readme_claims.rs` and `crates/configurant-tui/tests/readme_claims.rs` pin the statements. `docs/FRESH-EYES-TRIAL.md` records two registry trials of 0.15.7: the root crate, the three scans, and the terminal and window programs' refusals. `docs/MUTATION.md` records a mutation pass of `crates/configurant-scan/src/lsp.rs`: 16 mutants, 12 caught, none missed, one timeout (a mutant that never gives up on a silent server) and 3 unviable. `docs/MUTATION.md` records a mutation pass of `configurant-secretant` (17 mutants, none missed) and of `crates/configurant-secrets/src/lib.rs` (30 mutants, 3 missed, all equivalent).

## 0.15.8 — five more root-crate files have a mutation pass with known-bad tests

`docs/MUTATION.md` records the mutation pass over `module`, `main`, `lib`, `persistant` and `schema` of the root crate. Ten mutants that no test caught now each have one: `module.rs` `validate_all` and the `ChoiceList::on_change` guard (`tests/mutation_pass_root_module.rs`), the progress lines of `configurant transfer` and the empty parts of `--mount NAME=FILE` (`tests/mutation_pass_root_main.rs`). Two further mutants are equivalent and named with their reasons.

## 0.15.7 — the TypeScript scan runs on TypeScript 7's own language server

`configurant-scan --lang typescript` scans on TypeScript 7's own language server when pointed at it: `--server node_modules/@typescript/typescript-<os>-<arch>/lib/tsc --server-arg=--lsp --server-arg=-stdio`. It needs `lsp-bridge` 0.4.9, whose initialize request holds no `null` (TypeScript 7's server refuses one). A scan of a small TypeScript project on `typescript@7.1.2` confirms `process.env.X` against `@types/node` and rejects a look-alike. The start error of `typescript-language-server` on TypeScript 7 names both ways out: `npm install typescript@5`, or TypeScript 7's own server. The READMEs say so, and `tests/real_typescript7.rs` runs the scan on the library and on the documented command line.

## 0.15.6 — the TypeScript scan names the TypeScript 5 requirement; tests pin three README statements

When the TypeScript language server stops at start-up because the project's `typescript` package has no `tsserver.js` (TypeScript 7), `configurant-scan` appends the fix to the error: `npm install typescript@5`. The root README and the `configurant-scan` README say the TypeScript scan needs TypeScript 5. Checked with a scan of a small TypeScript project: `typescript@5` gives its three proposals and exit 0.

Three README statements have a test of their own, in `tests/known_bad_readme_claims.rs`: a bool flag followed by a separate `false` is refused as an unexpected argument (named by its position), `configurant project --from-env` layers the process environment and without it only the schema defaults show, and the key check reports another type's `value`, `rows` or `explain` call with a literal key as if it were ours. Each test fails when the code under it is changed.

Dependency floors are raised to the newest releases: `thiserror` 2.0.24 (four crates), `redactant` 0.1.25, `secretant` 0.3.9, and `@types/node` 26.6.12 in the scan test servers.

## 0.15.5 — known-bad tests for the root-crate mutants of edit, migrate, logging, error, keycheck and schema_edit

Six more known-bad tests pin behaviour of the edit session, fragment migrations, the logging module, the load error text, the key check and the schema editor. `docs/MUTATION.md` PR 13 lists the mutants per file and names the two that cannot change behaviour.

## 0.15.4 — raise five dependency floors to the latest releases; docs/SCAN.md names the current binary, front ends and lsp-bridge floor

Minimum versions are now `tokio` 1.55.0, `httpant` 0.10.10, `secretant` 0.3.5, `sha2` 0.11.3 and `url` 2.5.9. `Cargo.lock` is refreshed to match. `docs/SCAN.md` names the `configurant-scan` binary, says the TUI and GUI have an "Add from scan" step, and gives the `lsp-bridge` floor this crate requires.

## 0.15.3 — the scan language server is asked to shut down when a scan ends (lsp-bridge 0.4.7); tui and gui README keys

`configurant-scan` now requires `lsp-bridge` 0.4.7 or later, which sends `shutdown` and `exit` when a ready server is stopped. A new test with a fake language server checks that dropping an `LspResolver` asks the server to shut down once, and `docs/MUTATION.md` PR 12 records that the `Drop::drop` mutant is killed by it. The `configurant-tui` README now says what the edit prompt does (Tab fills it with the next choice, Esc cancels, a staged value shows as `old -> new`), that the first write of a new file makes no `.bak`, and that the screen waits for a key after a write. The tui and gui READMEs name PersistAnt (the `persistant` crate).

## 0.15.2 — gui and tui README gaps, two dependency floors

The `configurant-gui` and `configurant-tui` READMEs say what an `enum` and a `list` value need in a schema (`choices` for an enum; a list needs no extra field and its items are comma-separated, `\,` for a comma inside one) and give an example of `--require kv.ttl`. The floors of `zeroize` (1.9.2) in `configurant-secrets` and `getrandom` (0.4.4) in `configurant-web` are raised to the latest release, with a lock refresh. Verified with the workspace tests.

## 0.15.1 — README gaps found by a registry re-read at 0.15.0

Seven READMEs say more of what a stranger needs. The root README shows `config.value("api.token")` and what it returns and says the `explain` example uses the
example schema's own variable. The `configurant-gui` and `configurant-tui` READMEs give the install line, say `--file` is required and how to quit. The
`configurant-scan` README says which default forms it finds. The `configurant-secrets` README says `config.value` returns a `ConfigValue` that shows `<redacted>`
under `Debug` and `Display`, that the failure types implement `Display`, and which kind a name with a path in it gives. The `configurant-secretant` README has a
compile-checked example that makes a store with a passphrase, resolves, builds and reads the value back. The `configurant-web` README links the schema format and
says how the redirect shows the session path and which events the JSON API takes. `docs/FRESH-EYES-TRIAL.md` records the 0.15.0 re-trial: scan yes, tui yes with
caveats, gui yes with gaps, secretant no, root, secrets and web yes (web mostly). Docs only; no source change; the doc tests for secrets, web and secretant pass.

## 0.15.0 — **BREAKING**: `Config::value` returns a `ConfigValue`

**Breaking.** `Config::value` now returns `Option<ConfigValue>` instead of `Option<&Value>`. Read the value with `.expose()`; `.is_secret()` and `.type_of()` are there too. A `ConfigValue` shows `<redacted>` under `Debug` and `Display` for a secret key, and the value itself otherwise. `Config::get`, `rows`, `map`, `deserialize` and `explain` are unchanged. The crate's own code reads through a crate-private `raw_value`. `tests/known_bad_value_accessor.rs` was written first and failed on the previous release; it covers a secret and a plain key, the named method, an unset key, a parent key (`value("db")` is `None`: values are stored under their own keys), a table and a map (a secret in either is refused by the schema, pinned by name), and a `Vec`, map, tuple and `Option` of values. `cargo-semver-checks` 0.51.0 against 0.14.8 reports no break for this change (202 checks pass, 58 skipped): it has no lint for a changed non-unit return type, so the class rests on reading the signature.

## 0.14.15 — Documentation: the READMEs of the six member crates, after a fresh-eyes trial of each

`configurant-gui`, `-tui`, `-scan`, `-secrets`, `-secretant` and `-web` each had a fresh-eyes trial (a reader given only the README and the registry crate). They now show a small schema with a secret and the variable it comes from, `-secrets` has a complete program, `-scan` lists what each language needs and what `--accept` and `--write` do, `-secretant` says which `secretant` to use, `-tui` says it needs a terminal, and `-web` shows how a secret reaches the page. The `-secrets` and `-web` snippets are now compile-checked. Documentation only; no behaviour changed.

## 0.14.14 — Tests: transfer --prefer at the binary, the public items no test named; floors raised

Tests and floors only, no shipped code changed. `configurant transfer --prefer` is driven through the binary (a met preference, an unmet one that never stops the copy, several, a malformed one refused by name, and a preference is not a requirement). `ValueDef::section_title`, `Value::type_of`, `Value::from_toml` and `TransferJob::run_with_progress` have tests that name them. The minimums of `tokio` (1.54.2), `clap` (4.6.10), `toml` (1.2.3) and `redactant` (0.1.21) are raised to the latest releases.

## 0.14.13 — dependency floors raised to the latest releases; lock refreshed

`persistant` 0.30.21 (root, `configurant-gui`, `configurant-tui`), `eframe` and `egui_kittest` 0.38.1, `httpant` 0.10.8, `lsp-bridge` 0.4.6 and `secretant` 0.3.0 (`configurant-secretant`) are the new minimums, and `Cargo.lock` takes them with the rest of the compatible updates. No source changed: the workspace builds and passes its tests against `secretant` 0.3.0 as it did against 0.2.x.

## 0.14.12 — Mutation testing: the language-server grace is pinned by a real-server test

Tests and docs only, no shipped code changed. A new test asks a real `rust-analyzer` for a name it resolves and then for one it cannot,
and checks the miss comes back after the short grace (not at once, not after the whole wait). The mutants of `lsp.rs` lines 124 and 135
were run against it: the grace conditions are caught; the server's shutdown on drop is named in `docs/MUTATION.md` as not observable.

## 0.14.11 — the tui and gui binaries' start-up helpers moved into a public `launch` module

No behaviour change. In each of `configurant-tui` and `configurant-gui`, `write` (the confirmed text saved with its `.bak`), `endpoint_answers`
(the `--endpoint` answers, checked before the screen opens, never echoed) and `persistant_module` (the PersistAnt module the flags describe)
moved out of `main.rs` into a new public `launch` module so tests can call them; the public API of each crate gains those three functions and
nothing else. The ten mutants they carried in `main.rs` are now pinned by `tests/mutation_pass_launch.rs` (see `docs/MUTATION.md`, PR 9).

## 0.14.10 — Mutation testing: the unix-only mutants run on Linux

Tests and docs only, no shipped code changed. The mutants a Windows host cannot reach were run on Linux: the whole of `configurant-secrets`
`file.rs` has no survivor (39 mutants, 35 caught, 4 unviable), and the two survivors in `exec/run.rs` (the mode a step asks for, an undo
that cannot look at its path) are killed by `tests/mutation_pass_unix.rs`. The README says what `explain` shows without `--file`, and
`docs/FRESH-EYES-TRIAL.md` records the sixth trial (0.14.8 from crates.io).

## 0.14.9 — Mutation testing: the leftovers of the window and the terminal

Tests only, no shipped code changed. The scroll heights of the `gui` value and proposal lists and the spacer row of the `tui` proposal
list are now pinned by tests (6 mutants, 6 caught on a proof rerun); the mutants that no test in this build can reach (the window and
terminal entry points, a URL backend, a language server, a double click) are named with their reasons in `docs/MUTATION.md`.

## 0.14.8 — Tests: the test scratch directories no longer collide when a process id comes round again

Three executor test programs (`known_bad_exec`, `known_bad_exec_run`, `known_bad_exec_undo`) named a scratch directory by process id
and never removed it, so a later process with the same id found an earlier run's state file and failed. Measured over 100 runs each with
stale directories seeded for nearby process ids: before the fix 10, 22 and 19 runs failed (the last two on 14 and 10 different tests);
after it, 0, 0 and 0. The executor tests now remove their scratch directory when they end, and the sixteen other process-id directories
(`cli`, `known_bad_keycheck`, and the `gui`, `tui` and `scan` tests) start from an empty directory. `cli` and `known_bad_keycheck` failed
0 of 100 runs either way, because they clean up after themselves. Tests only: nothing in the shipped code changes.

## 0.14.7 — Tests: mutation pass on the root files not yet mutated and the reachable leftovers; the dependency lock refreshed; a test temp-directory flake fixed

Mutation-tested `exec/run.rs`, `exec.rs`, `persistant/transfer.rs`, `wizard.rs`, `view.rs`, `project.rs`, `value.rs` and `json_schema.rs`
one file per run at `--jobs 1`, and killed the survivors that a test can reach (the rest are named in `docs/MUTATION.md` with their
reasons), plus the `web` follow-up-steps list and the `tui` copy spinner. Refresh `Cargo.lock` (serde, serde_json: persistant 0.30.20,
toml_edit 0.25.22) and raise the floors in the manifests to match. Three executor tests named their temporary directory by process id and
never cleared it, so a reused process id failed with `StateMismatch` or `AlreadyExists`; they now start from an empty directory.
Tests and docs only: nothing in the shipped code changes.

## 0.14.6 — Tests: `configurant-gui` mutation next pass, and the jobs and target directory of the runs recorded

Four more survivors of the whole-crate `cargo mutants` run of `configurant-gui` are killed: the quit chord (Command-Q quits, a plain Q
does not), the detail pane's choices line, the Scanning screen and the edit box's focus rule (leaving it with Tab does not stage a
value). Verified by re-running each alone at `--jobs 1`: 4 caught. The 13 left are named in `docs/MUTATION.md` with the reason, and the
file now records that every run used `--jobs 1` with a target directory of its own. Nothing in the shipped code changes.

## 0.14.5 — Tests: mutation pass over `configurant-tui`, `configurant-gui` and `configurant-scan`

Whole-member mutation testing (`cargo mutants --all-features`) of the three front ends, 530 mutants. New tests: the key and hint text
of the terminal front end, the endpoint prompt, the scan screens, the review's restart and plan lines, the command lines' refusals
(`configurant-tui` and `configurant-gui` binaries), and the Rust, Python and TypeScript readers of `configurant-scan` (positions,
defaults, comments, look-alikes). The scan job's `Debug` is shown never to name the schema text. Survivors that no test can tell, and
those that need a terminal, a window or a language server, are named in `docs/MUTATION.md` with the reason. Nothing in the shipped
code changes.

## 0.14.4 — Tests: mutation pass over `configurant-secrets`, `configurant-secretant` and `configurant-web`

Whole-crate mutation testing (`cargo mutants --all-features`) of three workspace members, 252 mutants: the survivors are named in
`docs/MUTATION.md` with the tests that kill them or the reason none can. New tests: `Resolved` and error joining in `secrets`, the
unlock timeout in `secretant`, and the guard functions, style sheet, steps, buttons, idle handling, bool and restart rendering in
`web`. The two read-only tests in `known_bad_atomic_save.rs` now share one helper holding the single `allow`, so the GOV-010 count
returns to its old value. Verified by re-running each survivor alone with the new tests in the tree: 30 caught and 16 timeouts
(hangs the tests detect); the one survivor of that rerun (`page.rs` 136:27) is equivalent and named. Tests that waited on `Web::finished()` are now bounded, which turned 13 timeouts into caught mutants. Nothing in the shipped code changes.

## 0.14.3 — CI

The `deny` job runs cargo-deny from the checksummed release binary of CodeRipper's composite action (cargo-deny 0.20.2, SHA-256 checked, no Docker Hub pull, which throttles) instead of the EmbarkStudios Docker image. The job name, the checks and `deny.toml` are unchanged.

— lane: coderipper

## 0.14.2 — Tests: the second mutation pass (`migrate`, `schema`, `edit`, `keycheck`, `logging`)

`cargo-mutants` run over `migrate.rs`, `schema.rs`, `edit.rs`, `keycheck.rs` and `modules/logging.rs`: every real survivor now has a test (carrying a file or a mount back to its own version and refusing target 0 and above the file, restoring a value already in place, each way a flag can be wrong, an int against an equal float bound, the line and column of a parse error, numbered step ids, every field a mount override may not set, a directory or read-only file named by `save_with_backup`, a blank first line and computed names in the key check, the quoting and cut of a refused log token and its suggestions). The equivalent mutants and the timeouts are justified in `docs/MUTATION.md`; each new test was shown to kill its mutant by rerunning only those mutants. No library code changed.

README: how a bool flag is written and that `keys` takes the schema and then the source directory (a fifth fresh-eyes trial, against crates.io 0.14.1, is recorded in `docs/FRESH-EYES-TRIAL.md`).

## 0.14.1 — Tests: the first mutation pass; CodeRipper 0.52.4 pin; README fixes; capant 0.1.27

`cargo-mutants` run over `typo.rs`, `config.rs`, `ports.rs`, `paths.rs` and part of `schema/check.rs`: every real survivor now has a test (a `config_version` out of range, an empty unknown table, a bool flag on the command line, typed access to float, bool and path, `Debug` of a config with a secret, a 253-character host name, which way a path is not absolute, `within` on Unix and Windows, step ids with `-` and `_`, choices and ranges on the wrong type); the equivalent mutants and the timeouts are justified in `docs/MUTATION.md`. Each new test was shown to kill its mutant by rerunning only those mutants.

`ci.yml` pins CodeRipper's reusable `portfolio.yml` at commit `2cd65692` (tag `v0.52.4`), whose workflow sets CodeRipper 0.52.3; the job log line `installed: coderipper` is the proof. `capant` 0.1.27 (CodeRipper SUP-015). README: the commands say the schema file comes first and what `migrate` prints for a schema with no migration steps; one comment named code the example does not use. A fourth fresh-eyes trial is recorded in `docs/FRESH-EYES-TRIAL.md`.

## 0.14.0 — **BREAKING**: persistant 0.30; newest capant, httpant and redactant

`persistant` 0.29.6 to 0.30.2 (root crate, `configurant-gui`, `configurant-tui`); a project that uses `configurant::persistant` must move its own `persistant` dependency to 0.30 (`docs/UPGRADING.md`). No source change was needed: the whole workspace compiles with all targets and features. Also taken to their newest in the lock file: `capant` 0.1.23, `httpant` and its client, core and server crates 0.10.2, `redactant` 0.1.21 (CodeRipper SUP-015, sweep of 2026-12-16). `generic-array` stays held upstream (`ROADMAP.md` row 49).

The advisory `portfolio` job now calls CodeRipper's reusable workflow at tag `v0.52.2` (commit `031706d9`), pinned by commit as before; that workflow sets the CodeRipper version it installs (0.52.0 at that commit), so the job's own log is the proof of what ran.

## 0.13.5 — smaller `schema.rs`, a glossary, six dependencies refreshed, a lint reason

Findings of a whole-repository CodeRipper 0.52.0 sweep (`ROADMAP.md` rows 48 to 53): the schema's self-checks moved to `src/schema/check.rs` (MOD-005; no behaviour change, no public API change); `GLOSSARY.md` added (DOC-009); `indoc`, `jobserver`, `rustc-hash`, `zlib-rs`, `zune-core` and `zune-jpeg` taken to their newest versions in the lock file (SUP-015); the one `allow` without a reason now has one (GOV-010). Not ours, recorded in the ROADMAP: `generic-array` is held at 0.14.7 by `crypto-common`, and the duplicate `hashbrown` and `windows-sys` versions come from `eframe`, `wgpu`, `winit`, `petgraph` and `lsp-bridge`.

The advisory `portfolio` job now calls CodeRipper's reusable workflow at tag `v0.52.0` (commit `ccde62b9`), pinned by commit as before; it was the 0.48.1 commit. The workflow file sets which CodeRipper version it installs (`CODERIPPER_VERSION`, 0.48.27 at that commit), so the tool the job runs is whatever that file says, not 0.52.0.

CodeQL alert #46 (`rust/cleartext-logging`, `tests/known_bad.rs`, open on main since 2026-12-14): the assert in `an_unknown_migration_operation_suggests_too` no longer formats the parse error into its message, so no schema-error value flows into a log line. The test still asserts the same condition.

## 0.13.4 — hub card example range ends on the closing brace

`easyants-card.toml` named `example_lines = [2, 10]`, one line short of the quickstart's final `}`, so the hub showed a program without its closing brace (found by the hub's fresh-eyes trial 2026-12-16). The range is now `[2, 11]`. New test `the_card_range_is_the_whole_example` reads the card and requires the range to start after the SPDX header, end on the example's last line, which must be `}`, and keep braces balanced. Checked by restoring `[2, 10]`: the test fails; with `[2, 11]` it passes. The earlier card tests only ran the example and compared it with the README, and never read the range.

## 0.13.3 — README: Rust version, `project` options, `migrate --from`; a test for plans with two transfers

A fourth fresh-eyes trial (a Sonnet subagent given only the README, building 0.13.2 from a local export) passed the quickstart, a four-setting program with file, environment and flags, and every CLI subcommand named. It needed three guesses, now answered in the README: the Rust version (1.95, edition 2024), what `project` reads (`--file`, and `--from-env` for the process environment), and what `migrate --from` means.

A mutation pass over the tests of 0.12.2 to 0.13.2 (seven mutations: three on the mount env, flag and table names, four on the private `Transfer`) found one survivor: a `pair` that took the first of several data transfers instead of none. New TUI test `a_plan_with_two_transfers_starts_neither_and_says_so` kills it (checked by applying the mutation: the test fails; restored: it passes). The GUI copy of `pair` is pinned to the TUI's by `transfer_copies_agree`. No code or API change.

## 0.13.2 — a test pins the GUI and TUI `Transfer` copies together

The GUI and TUI each keep a private `Transfer` on purpose (a shared one would be a public API commitment). A new test, `crates/configurant-gui/tests/transfer_copies_agree.rs`, asserts that their shared methods (`needs`, `pair`, `line`) are the same text in both crates, so the two cannot drift apart. It checks that the extraction found all three methods, and it skips outside the workspace. Verified by changing one string in the TUI copy of `line`: the test failed, and passed again once restored. Test only; no code or API change.

## 0.13.1 — Internal: smaller `App` types in the GUI and TUI

CodeRipper MOD-005 flagged the `App` types of `configurant-gui` (39 members) and `configurant-tui` (37). Their data-transfer state (`setup`, `report`, `skipped_copy`, `progress`, and the TUI's `ticks`) now lives in a private `Transfer` type that also owns `needs`, the one-transfer lookup and the done-screen line, and the list state (`fields`, `selected`, and in the GUI `input` and the focus flags) in a private `Screen` type. No public item changed. Verified: the GUI (20) and TUI (18) tests pass with all features, clippy is clean, MOD-005 now passes for both crates, and replacing the skipped-copy line's text fails `writing_without_copying_takes_a_deliberate_button_and_a_second_yes`.

## 0.13.0 — **BREAKING**: take `persistant` 0.29

`persistant` moves from 0.21 to 0.29 (`configurant`, `configurant-gui`, `configurant-tui`). `configurant::persistant` re-exports `Durability`, `EndpointSpec` and `Endpoint` from it, so code using that module must move its own `persistant` dependency to 0.29 (row added to `docs/UPGRADING.md`). No source change was needed: `cargo check --workspace --all-features --all-targets` and `cargo test --workspace --all-features` pass. ROADMAP rows 46 (this) and 47 (`App` size, candidate) added.

## 0.12.2 — Tests: two mounts of one fragment

Adds `two_mounts_of_one_fragment_load_independently_and_keep_secrets_apart` to `tests/known_bad_fragments.rs`, closing the known gap that two mounts of one fragment under two names were only checked at parse time. It loads both mounts: each reads only its own derived env var and flag, the untouched mount keeps its own default, a secret set on one mount is absent from the other and never appears in `explain`, `Debug` or `help`. No library code changed. Mutation check: making every mount derive the flag `--public-...` fails this test (at the mount step, as the older two-mounts test also does), and the restored code passes 13 of 13.

## 0.12.1 — Dependencies: refresh the lock file; `httpant` 0.10

`cargo update` brings the lock file to the newest compatible versions (150 crates were behind, found by the CodeRipper SUP-015 sweep), including `rustix` 1.1.5 -> 1.1.6, which fixes RUSTSEC-2026-0486 (xattr reads of a zero-length buffer; the 0.38 line is unaffected), `eframe` and `egui` 0.38.1, `serde_json` 1.0.157 and `clap` 4.6.10. `configurant-web` now requires `httpant` 0.10.0 (was 0.9.0). No source change. Verified with `cargo test --workspace --all-features`: everything passes once `npm ci --ignore-scripts` is run for the scan real-server tests; `cargo deny check` is clean (advisories, bans, licenses, sources).

## 0.12.0 — **BREAKING**: the GUI uses eframe 0.38

**Breaking:** `configurant-gui`'s public `App::ui` takes `&mut egui::Ui`, so code that embeds it must move to `egui` 0.38
(and `eframe` 0.38 if it uses it).

`configurant-gui` moves to `eframe` and `egui_kittest` 0.38.0 (`accesskit` 0.25.2). The three waived unmaintained notices
(`zvariant`, `zbus_names`, `zvariant_derive`) are unchanged and still reached only by `configurant-gui`.
A schema edit's parse error now gives the line. Correction to 0.11.6: parse errors do not quote the offending line or a value,
but an unknown field or variant name is still shown.
`Cargo.lock` takes `pin-project-lite` 0.2.19 in place of 0.2.17, which is yanked.
Documentation: README, upgrading notes and threat note corrected after checking their claims against the code.
Releases up to 0.11.4 could show schema text in parse errors; check your logs if a schema held a secret.

## 0.11.6 — Redact source text in schema parse errors

A schema or fragment that fails to parse is now reported by message, line and column, without source text.
`span()` on the error inside `SchemaError::Parse` is now `None`.

## 0.11.5 — Scan assist reads every TypeScript and JavaScript extension

`configurant-scan --lang typescript` now scans `.tsx .jsx .mts .cts .mjs .cjs` as well as `.ts .js`; before, it listed them and reported the scan as partial. Needs `lsp-bridge` 0.4.4 (was 0.4.0), which tells the language server what these files are. Verified with the real TypeScript server: with 0.4.0 the new test leaves four of six reads unresolved. Also: internal notes removed from the repository; ROADMAP and HANDOFF updated to match.

## 0.11.4 — adoption records brought up to date

`ROADMAP.md` rows 12 and 24 and `docs/adoption/README.md` now say that all three offered patches were taken up:
WebHostAnt (#72), `synapsed` ports (synapse #400) and AntSpawn (on 0.11.3). Read from each repository on 2026-12-11.
Documentation only.

## 0.11.3 — dependency update

`Cargo.lock` takes `serde` 1.0.230 in place of 1.0.229, which is yanked. ROADMAP row 3 is marked done (its
blocker, row 4, is done).

## 0.11.2 — screen-reader CI title check

The `screen-reader` job failed on `main` at 0c41afd: NVDA said the window title without the `window` role, and the
check required both. It now requires the title alone. Verified against that run's speech: the old pattern rejects it,
the new one accepts it, and the new one rejects it with the title changed.

## 0.11.1 — test: `configurant explain --file`

A test runs `explain --file`: the file layers above the default and below the environment, and a secret written in the file is refused without being echoed. Checked by dropping the file load in `explain`: the test fails.

## 0.11.0 — **BREAKING**: an empty secret file is refused; scan and secrets probes; README fixes

Requires `serde_json` 1.0.157, which fixes the two published advisories RUSTSEC-2026-0649 and RUSTSEC-2026-0650.

**Breaking:** the `file` secret source now refuses an empty secret file (`SourceFailure::Empty`). To opt in to empty files: `FileSource::allow_empty(true)`, or set `CONFIGURANT_ALLOW_EMPTY_SECRETS=1` when the source is built by `FileSource::from_env`. A file holding a value is unchanged. Known-bad test with mutation: empty, newline-only and CRLF-only files, the opt-in by builder and by environment.

Also eleven known-bad tests for `configurant-scan` and `configurant-secrets` (literal defaults beside secret names reach no output; non-text source and hostile server replies are errors without contents; unknown `--accept` names list the proposals and write nothing; trailing newline shapes, directory in place of the file). One fix: `AcceptError::Unknown` read "proposed: " with an empty list when nothing was proposed; it now says "nothing is proposed".

Documentation only. A second stranger (a Sonnet subagent, README only, crates.io 0.10.1) found every earlier complaint answered and listed five new spots: the "In your own project" snippet did not say it needs the `use` line and a `main` returning `Result`; the Status line still said 0.8.x; the scanner paragraph carried 0.8.14 and "next release" wording; the `project --format` values were not named. All four fixed in prose outside the code blocks that CI builds. Not changed: whether `explain` on the command line can take a config file (not verified); `docs/FRESH-EYES-TRIAL.md` records the trial.

## 0.10.1 — CI

Moved the pinned `actions/checkout` to v7.0.1 and `actions/setup-node` to v7.2.0, which run on Node 24.
The v4 pins target the deprecated Node 20. No crate code changes.

## 0.10.0 — **BREAKING**: `persistant` 0.21.0; configurant-scan fixes

The `persistant` requirement moves from 0.19.0 to 0.21.0 (`unisql` 0.28.0). Its types are part of `configurant::persistant`, so a program that names `persistant` itself must move with it.
No configurant code changed: nothing here uses `chrono`, sqlx's `chrono` feature or `sql-chrono`, all of which 0.20.0 removed or deprecated.
From 0.21.0, MySQL and MariaDB key-value batches lock per-key rows, not one global row: processes on the old and new version sharing a store do not exclude each other on that lock.

`--server <path>` naming the default server keeps its `--stdio` when no `--server-arg` is given (it was dropped, and the
Python and TypeScript scans timed out). On Windows a bare server name is also found as a `.cmd` shim in an absolute
`PATH` directory, as npm installs it. ROADMAP row 43. Tests: `crates/configurant-scan/tests/server_command.rs`.

A partial scan report also lists the file and line of every call the language server could not resolve (`Proposals::unresolved_sites`). ROADMAP row 42.

A Python `os.environ["X"]` read with no default at any read is proposed as `required` (`Proposal::required`, `schema_edit::NewValue::required`). ROADMAP row 44.

The README's "In your own project" code and schema are now built and compared in the tests (`tests/own_project`). ROADMAP row 45.

The README's `type` comment now says that tables and maps are declared with `[[table]]` and `[[map]]`, not as a `type`.

The locked `httpant` moves from 0.9.0 to 0.9.6; the requirement is unchanged.

## 0.9.0 — **BREAKING**: PersistAnt 0.19; a database URL with no TLS mode now requires TLS

The `persistant` requirement moves from 0.17.1 to 0.19. Its types are part of `configurant::persistant`'s public API,
so code that names them must use 0.19 too.

**Behaviour change for applications that enable a SQL registry feature of `persistant`:** a connection string that
names no TLS mode now requires TLS, and a server without TLS is refused. To keep a plain connection, write
`?sslmode=disable` (MySQL and MariaDB: `?ssl-mode=DISABLED`). Requiring TLS does not check the server's certificate;
use `sslmode=verify-full` (`ssl-mode=VERIFY_IDENTITY`) over an untrusted network. Details: PersistAnt's 0.19.0
changelog entry.

configurant itself enables only `persistant`'s base `registry` feature and its tests open no database server.

## 0.8.15 — README: loading layers, schema and file examples, scanner use

**Correction.** The README of the published versions 0.5.16 through 0.8.14 (including 0.8.13 and 0.8.14) said of its
hello-world that a `--flag`, an environment variable or a config file would change the value. That was false: loading of
environment variables, flags and files is not automatic. The library reads nothing by itself; your code must hand each
layer to the loader with `.file(name, text)`, `.env(map)` and `.cli(args)`. Found by a fresh-eyes trial
(`docs/FRESH-EYES-TRIAL.md`). The README, crate description and crate documentation now say so, with
a worked "In your own project" section and scanner instructions. No code change. ROADMAP rows 42 to 45 hold the gaps that need code; adoption status is in `docs/adoption/README.md`.

## 0.8.14 — every public item documented

ROADMAP row 36: every public item of the library crates is documented, enforced by `#![warn(missing_docs)]` (CI builds with `-D warnings`). Also a `configurant-scan` test fixture builds its stand-in secret default at run time, so the secret scan no longer reads the source as holding one (SEC-002).

## 0.8.13 — GUI read by a screen reader

ROADMAP row 12: adoption patches for synapsed and AntSpawn, and row 24's WebHostAnt schema fragment, in `docs/adoption/`; rows 10, 12 and 24 updated.

ROADMAP row 8: a CI job runs NVDA against `configurant-gui` and checks what it says. It found that the review screen was silent; the review, schema review, write-without-copying and result screens now focus a summary that is read aloud. New `wgpu` feature of `configurant-gui` draws without OpenGL 2.0 (virtual machines, CI runners).

ROADMAP row 39: schema, fragment and configuration text larger than `MAX_TEXT_BYTES` (1 MiB) is refused by name before parsing (new `SchemaError::TooLarge`). `tests/known_bad_hostile.rs` drives mutated and deeply nested input through load, migrate and the editor; it found no panic.

ROADMAP row 38: `docs/THREAT-MODEL.md`.

ROADMAP row 35: `docs/GUIDE.md` (loading, every load error, exit codes).

ROADMAP row 37: `docs/UPGRADING.md` (compatibility promise and upgrade steps).

ROADMAP row 41: CI builds and tests on macOS too.

## 0.8.12 — scan assist for Python and TypeScript

`configurant-scan --lang python|typescript` (library: `scan_lang`, `Language`) proposes schema entries for `os.getenv`/`os.environ` and `process.env` reads, each confirmed by pyright or typescript-language-server; file types the server cannot be told about make the scan partial. `--write` now saves atomically through `save_with_backup`. Verified against the real servers and with scripted known-bad tests.

## 0.8.11 — atomic config saves, and `.bak` keeps the file's permissions

`configurant::edit::save_with_backup` (used by the TUI, GUI, browser wizard, transfer front ends and now `configurant migrate --write`) no longer rewrites the file in place: the new text goes to a temporary file beside it, is flushed and renamed over it (ROADMAP row 34). Before, a crash or a full disk mid-write left a truncated file, and on Unix the `.bak` of a `0600` file was created with the default mode. Behaviour changes: a symlinked file stays a link and its target is replaced; a read-only file is refused; the saved file is owned by the saving user and other hard links keep the old text. Tests: `tests/known_bad_atomic_save.rs` (the replace-not-rewrite test was red before the change). Also the 2026-12-04 completeness read as ROADMAP rows 34 to 41. Every library and binary root now has `#![forbid(unsafe_code)]` (row 40; the bin `configurant-scan-fake-lsp` is test support and is not changed).

## 0.8.10 — CI: portfolio workflow pin to CodeRipper 0.48.1

Moved the `portfolio.yml` pin in `.github/workflows/ci.yml` from CodeRipper dc45e36 to 467fd259 (CODERIPPER_VERSION 0.48.1), per pm-ants. CI-only; no crate code changed. Verified by the PR checks running at the new pin.

## 0.8.9 — CI: portfolio workflow pin moved to CodeRipper dc45e36

The `portfolio` job in `.github/workflows/ci.yml` now calls the CodeRipper portfolio workflow at
`dc45e3632ab9f471292458e5ccba5f375084a70a` (was `c72a6e0`, 0.47.5), as pm-ants asked on 2026-11-24. The lock already holds
`url` 2.5.9 (RUSTSEC-2026-0592) and has no `cookie` entry (RUSTSEC-2026-0594), so no lock line changes and no
advisory is ignored. Verified by the portfolio check's result on this PR.

## 0.8.8 — secretant 0.2.4, httpant 0.9.0

Bumps the `secretant` dependency of `configurant-secretant` from 0.2.1 to 0.2.4 (published 2026-11-22), and `configurant-web`'s `httpant` from 0.7.10 to 0.9.0 (row 32). No source change for either. Verified by `cargo check --all-targets` and the tests of both crates (adapter, README doctest, rotate; `configurant-web` 30 tests including the strict 403-with-unwanted-body test, configurant#111).

## 0.8.7 — configurant-secretant README snippet is a compile-checked doctest; rotate test

The `configurant-secretant` README snippet is now a `no_run` doctest (`cargo test -p configurant-secretant --doc`), so the next audit need not read it. It caught a real defect: the old snippet's `?` on `SourceFailure` (not a `std::error::Error`) never compiled; it now maps errors with `{e:?}` and shows the `Resolved::into_loader` step. `ReadUnlock::Os` is compiled but not executed (it needs the OS keyring). New test `a_rotation_is_a_new_version_and_the_next_fetch_sees_it` runs what `secretant rotate NAME` does in 0.2.1 (`describe`, then `put`) on a real `FileStore`: version 2, the adapter fetch sees it, version 1 is kept. The `secretant` CLI itself is not run. No API change.

## 0.8.6 — SecretAnt adapter crate `configurant-secretant`

New workspace crate `configurant-secretant`: `SecretAntSource` implements `SecretSource` over `secretant::SecretReader` (secretant 0.2.1 from crates.io), so `source = "secretant:<name>"` reads a secret from a SecretAnt store at load time (ROADMAP rows 4 and 25, `docs/SECRET-SOURCES.md` slice 4). The store path and unlock are the application's, never the schema's. SecretAnt's four error classes map to `NotFound`, `Denied`, `Unreachable` and `TimedOut`; an entry that is not UTF-8 is `Invalid`; an empty or control-character name is refused before any read. Nothing the store holds reaches an error or `Debug`. Six tests (known-bad first: failure kinds with the canary planted, bad names, environment override, rotation, redaction through `resolve` and `explain`); each of three mutations (Denied mapped to Unreachable, lossy UTF-8, no name check) fails a test. Not checked: a store unlocked with the Windows OS wrap or a recovery key (only the passphrase path is tested).

## 0.8.5 — Docs: module cycles removed (MOD-002)

Docs only: internal notes.

Code, no behaviour change (CodeRipper MOD-002): the typo-suggestion helper moves from `error` to a private `typo` module, so `error` and `schema` no longer use each other; `StepView` and `WizardView` move to `view`, still re-exported as `configurant::wizard::{StepView, WizardView}`, so `view` and `wizard` no longer use each other. Verified: clippy on the workspace with all targets and features has no warnings, and `cargo test -p configurant --all-features` passes (36 test binaries ok, none failed).

## 0.8.4 — README status and secrets wording; scan grace for a missed call (#108); must_use on apply

README: status line says 0.8.x, the field list gains `privileged`, and the secrets sentence names the `source` route (the 19-field list was diffed against `ValueDef` in `src/schema.rs`: `privileged` was the only one missing). Both `allow(dead_code)` carry a reason. `Driver::apply` and `Wizard::apply` are `#[must_use]`; the 21 test calls that dropped the reply now say `let _ =`.

`configurant-scan`: after the server has answered one call, a later call that misses is asked again for up to 3 s (`READY_GRACE`) before it counts as unresolved. The real rust-analyzer test now reports `unresolved`, `proposals` and `rejected` as numbers when it fails. This is a hedge against the #108 hypothesis (indexing not finished); the cause is NOT verified and #108 stays open until a nightly run is clean. Verified: `cargo check --workspace --all-targets --all-features` has no warnings; `configurant-scan` tests (15 known-bad, 5 cli, 2 real rust-analyzer) and `known_bad_wizard`/`known_bad_view`/`quickstart_example` and the doctests pass on Windows.

## 0.8.3 — CI: portfolio workflow pinned to CodeRipper 0.47.5

The `portfolio` job now calls `ciresnave/coderipper/.github/workflows/portfolio.yml` at `c72a6e03479d914de8ea8a73609ba73e93a0de92` (CodeRipper 0.47.5, was 0.9.24). `.coderipper.toml` already uses current rule ids (`SUP-002`, `SEC-006`), so `tools/migrate-rule-ids.py --dry-run` reports nothing to migrate. No code change. Verified by reading the Portfolio job of this PR.

## 0.8.2 — configurant-scan tests find their fake language server on Cargo 1.100

Cargo 1.100 puts test executables under `target/<profile>/build/<pkg>/<hash>/out/`, so the `cli` tests, which located the
`fake_lsp` example from `current_exe()`, failed 2 of 5 (`a_server_that_cannot_resolve_makes_the_scan_partial_with_exit_2`,
`server_args_reach_the_server`). The fake server is now a bin of the package (`configurant-scan-fake-lsp`, test support
only, behind the off-by-default `test-support` feature that a self dev-dependency turns on for tests, so `cargo install` does not ship it) and the tests take its path from `CARGO_BIN_EXE_configurant-scan-fake-lsp`, the only path Cargo promises on every
layout. Verified on cargo 1.100.0: red before, green after. Found by the PM's scan of tracked files. No library change.

## 0.8.1 — httpant 0.7.10, refused requests reliably deliver their 403

`configurant-web` now needs httpant 0.7.10 (was 0.5.19). A refused request whose body was never read (a foreign `Host`, a bad origin) now reliably gets its 403: httpant drains the unread body, up to 8 MiB, before it answers, where it used to lose the answer to a TCP reset on Windows (configurant#111, httpant#70). The guard test covers 50 B, 16 KB, 70 KB, 1 MB and 5 MB bodies, strict 403 each. — lane: configurant

## 0.8.0 — **BREAKING**: persistant 0.17.1

PM notice 2026-11-12 (PersistAnt 0.17.1 published, a 0.17 breaking line): every `persistant*` pin moves from 0.16.4 to 0.17.1 (`configurant`, `configurant-gui`, `configurant-tui`; the six `Cargo.lock` entries follow). `configurant::persistant` re-exports persistant's `Endpoint`, whose `Url` variant is now deprecated, so a consumer that builds `Endpoint::Url` gets the deprecation (use `Endpoint::Secret(ConnectionSecret::literal(url))` or `Endpoint::url_env(name)`). We still accept a caller's `Endpoint::Url` and still hide it: the two places that read it carry `#[allow(deprecated)]` with a reason, and the leak tests (`src/persistant/transfer.rs`, `tests/known_bad_transfer.rs`) now run for both the `Secret` form and the deprecated `Url` form. Verified: clippy `-D warnings` default and all features, and the full workspace suite with `--no-fail-fast`, default and `--all-features`, 0 failures.

## 0.7.10 — a refused request with a small unread body still gets its 403 (guard)

Issue #111 (PM ruling 2026-11-12): `a_refused_request_with_an_unread_body_still_gets_its_403` is a strict guard (no abort accepted) for a refused foreign-`Host` `GET` that carries a 50 B or 16 KB body: a clean 403 every time, 12 full-suite runs with no failure. Bodies of 1 MB and 5 MB are reset instead of answered (30 of 30 in a probe, `httpant#70`) and a 70 KB body was reset in 3 of 6 full-suite runs; their acceptance test lives in that issue and is added with httpant's fix. An app-side bounded drain with `Connection: close` was built and dropped: it defended none of the failing cases. Test only; no product change.

## 0.7.9 — foreign-host test reports what the client received, accepts a refused-by-abort, soak job

Issue #109 (PM task and rulings 2026-11-12): `a_foreign_host_is_refused_on_the_json_routes_even_with_everything_else_right` failed on the windows runner with only "not refused". The test now collects every request not answered as it must be and reports the status code, the kind of any read error, the byte count and whether the body carried the view (numbers and an error kind only, never the body); `CONFIGURANT_FOREIGN_HOST_ROUNDS` repeats it on a fresh server each round. A captured sighting (1 in 2000 rounds under load: no bytes, `ConnectionAborted`, no view) led to the rule `refused`: a 403 without the view, or an abort with zero bytes, counts as refused; any other status, any bytes without a 403, any view, any other read error and an empty close fail. Two sabotage tests drive fake servers (200 with the view, 200 without, 302, 500, a 403 that leaks, a silent close; an abort after bytes, a reset) and show each fails the rule; widening the rule to accept a 200 fails both. New workflow `.github/workflows/foreign-host-soak.yml` (manual and nightly on main, not a PR check) runs just that test, 500 rounds, ubuntu and windows in 4 shards each, plus 4 windows shards under load. The server answering 403 reliably under load is a separate row. Test and workflow only; no product change.

## 0.7.8 — fragment kit v3 (tools only)

PM notice 2026-11-12: re-copied `tools/stamp-version.py` and `tools/check-fragment.py` from the portfolio kit, refactored after Codacy flagged the first copies (subprocess use, cyclomatic complexity). No library change and no change in behaviour.

## 0.7.7 — changelog fragments adopted

PM task 2026-11-12 (CireSnave: every PR stops editing version lines so stacked and parallel PRs stop conflicting): adopts the portfolio fragment kit. A PR now adds one `changelog.d/<topic>.md` and leaves every version alone; the gate runs `python tools/stamp-version.py <version>`, which sets the crate versions and the matching `Cargo.lock` entries and writes the CHANGELOG entry. New: `tools/stamp-version.py`, `tools/check-fragment.py`, `.github/workflows/changelog-fragment.yml` (checkout pinned to the SHA `ci.yml` uses), `changelog.d/README.md`. No library change. The kit's `stamp-version.py` first missed dependency lines written `{ version = "x", path = ... }`; the kit now matches both orders and this copy is the fixed one (13 lines stamped on a scratch copy, none left at the old number). Verified: a throwaway fragment with `--dry-run` lists the root and five crate `Cargo.toml` files, `Cargo.lock` and `CHANGELOG.md`. This PR bumps the version once itself (the one allowed bump). All crates move to 0.7.7.

## 0.7.6

- Docs only: ROADMAP row 31 marked done (slices 0.7.3 to 0.7.5); HANDOFF rewritten as current state. All crates move to 0.7.6.

## 0.7.5

- ROADMAP row 31, third slice (PM ruling 2026-11-10, option A: a config library that creates files owns their format version): `Confirmed::file_text` writes the markers on a file the editor creates. A file with no content gets the application's `config_version`; a table for a mounted library that the edit creates gets that library's. An existing file is never stamped (the editor cannot know which version an unmarked file is at; `configurant migrate --from N` stamps it), an existing marker is never changed, and an edit that changes nothing writes nothing. This changes the text `file_text("")` returns (one more line, `config_version = N`). Tests: `tests/known_bad_markers.rs` (6); disabling the stamp fails 2. All crates move to 0.7.5.

## 0.7.4

- ROADMAP row 31, second slice: `configurant migrate SCHEMA FILE --mount NAME=FILE` (repeatable) mounts a library's schema fragment before migrating, so the command carries the fragment's options to its own config version as well as the application's. A `--mount` without `NAME=FILE`, or a fragment file that cannot be read, is a named error (exit 2). `--to` still means the application's version. Test: `migrate_carries_a_mounted_fragments_options_with_mount_and_refuses_a_bad_mount` in `tests/cli.rs`; ignoring the mounts fails it. All crates move to 0.7.4.

## 0.7.3

- ROADMAP row 31 (PM task 2026-11-10: build ahead in small slices), first slice: fragment migrations. A fragment may now carry `config_version` (in `[fragment]`, default 1) and `[[migration]]` steps with keys relative to the mount; before this it was refused. The file keeps the fragment's version under the mount name (`[webhost] config_version = 2`). `Schema::migrate` carries the application's chain and then each mount's in one pass; `Schema::migrate_mount_back(text, mount, to)` carries one mount back down. The loader reads the marker (older gives `ConfigError::MountFileOutdated`, newer `MountFileNewer`) and does not treat it as a setting. A broken fragment chain is a `FragmentParse` error. Not built yet: the `migrate` command with a mounted fragment, and writing the marker when a file is first written (`docs/SCHEMA-FRAGMENTS.md` item 5). New `MigrateError` and `ConfigError` variants (both non-exhaustive). Tests: `tests/known_bad_fragment_migrations.rs` (8); the test that refused fragment migrations is removed; skipping the mount pass fails 2. All crates move to 0.7.3.

## 0.7.2

- ROADMAP row 27 (RedactAnt 0.1.2 published, notice 2026-11-08): redaction is now `redactant`'s. Our `REDACTED` constants in `src/config.rs` and `src/edit.rs` are `redactant::PLACEHOLDER` (same bytes, `<redacted>`), and the substring check behind `Config::deserialize`'s error (`Value::appears_in`) is replaced by `Scrubber::clean_or_drop`, with the same message as before. Redactant refuses a form under four bytes, so a short secret (a bool, a small number) is still matched directly and the whole message withheld: it over-redacts, never leaks. No behaviour change. Tests: the existing `binding_never_leaks_a_secret_into_its_error` fails when the scrubber is bypassed. Dependency: `redactant` 0.1.2. All crates move to 0.7.2.

## 0.7.1

- ROADMAP row 33 (PM task from CireSnave's ruling 2026-11-08, design D7; WebHostAnt is the named customer): projection. `Config::project()` returns the resolved non-secret values as `Var { name, value }` (the name is the schema's `env`) and `Projection::render(HostFormat)` writes them as `env` (`NAME="value"`), `wrangler` (a `[vars]` table) or `compose` (an `environment:` mapping, `$` doubled). `configurant project <schema> --format env|wrangler|compose [--file F] [--from-env]` prints it (the process environment is layered only with `--from-env`). A `secret` value is never read: it appears only as its variable name and its `source` reference (`# secret NAME`, `wrangler secret put NAME`, `NAME: ${NAME:?...}`). A value with no `env`, an unset value, a table or map and an invalid variable name are listed as `# skipped KEY: reason`, never silently dropped. Lists use the loader's escaping so they read back. Not built, by ruling: the embeddable question flow and any write-back from a host. Tests: `tests/known_bad_project.rs` (8); two mutations (secret not filtered; `$` not doubled) fail 3 and 1. All crates move to 0.7.1.

## 0.7.0

- **Breaking** (WebServAnt finding, 2026-11-08): `Config::deserialize` no longer creates an empty table for every schema key prefix. A table exists only once a value under it is set, as the doc always said, so a nested `Option<struct>` is `None` when nothing under it is set (it was `Some(default)`). A struct field that is not an `Option` and whose keys can all be unset now needs `#[serde(default)]`, or deserializing fails with a missing-field error. Tests: `tests/known_bad_unset_tables.rs` (2; the first was red before the fix); `known_bad.rs` marks its `db` field `#[serde(default)]`. All crates move to 0.7.0.

## 0.6.11

- Docs only: HANDOFF rewritten as current state (rows 6 and 13 done, main 0.6.10, next sweep 2026-11-14). All crates move to 0.6.11.

## 0.6.10

- ROADMAP row 13 (CireSnave 2026-11-07: "Row 13 is approved."): `Schema::json_schema()` and `configurant json-schema <schema>` export a schema as a JSON Schema (draft 2020-12) describing the configuration file, so an editor with JSON Schema support for TOML (taplo, Even Better TOML) completes keys, checks types and shows descriptions. Dotted keys nest; tables are arrays of objects; maps are objects of one value type; bounds, defaults, enum choices and `config_version` carry over; a required key makes its parents required; every object is closed (`additionalProperties: false`). A `secret` value is left out entirely (key, description, default): a file may not hold one. A value that takes a module's list exports as its plain type. No new dependency (a small JSON printer of its own); no feature needed. Tests: `tests/known_bad_json_schema.rs` (11) and a doctest; three mutations (secret filter removed; required not propagated; quote not escaped) each fail tests. All crates move to 0.6.10.

## 0.6.9

- ROADMAP row 6: `configurant transfer --from <id> --to <id> [--endpoint <id>=<path|env:NAME>]... [--require C] [--prefer C] [--min-durability volatile|process|machine]` runs the same copy-and-verify as the TUI and GUI, so all three front ends offer it. It prints "copying..." and "checking the copy..." to stderr and the report to stdout; exit 2 on any refusal. It changes neither the source nor any configuration file (edit the file yourself afterwards). A typed URL is refused without being echoed; an `--endpoint` for a backend on neither end is refused. Only built with feature `persistant-blocking` (`cargo install configurant --features persistant-blocking`), and only `memory` and `fs` exist in this binary, so `fs` to `memory` is a check, not a migration, until the binary offers a database backend. Tests: `tests/known_bad_transfer_cli.rs` (7); two mutations (the neither-end check removed; the answer echoed in an error) each fail one. All crates move to 0.6.9.
## 0.6.8

- ROADMAP row 7, the front ends: the TUI and GUI copy screens show how far the copy got ("copying: 120 of 500 records", then "checking the copy: ..."; "starting" before the first report) instead of a bare spinner. New in the library: `ProgressCell` (a shared slot the job writes and the screen reads; `TransferJob::with_progress`) and `Display` for `TransferProgress`. The front ends ask for the total (`count_first`, one extra key-only scan of the source). Counts only on the screen; no key, value or endpoint. Tests: one per front end plus two in `tests/known_bad_transfer.rs`; mutations (the job not given the cell; the cell not written; the verify wording) each fail one or two. All crates move to 0.6.8.

## 0.6.7

- ROADMAP row 7, the library part: the transfer reports progress. `PersistantModule::transfer_with_progress`, `transfer_blocking_with_progress`, `copy_between_with_progress` and `TransferJob::run_with_progress` call a `FnMut(TransferProgress)` with the phase (`Copy`, then `Verify`), the records handled so far and, with the new `TransferOptions::count_first`, the total; counts only, no key, value or endpoint, and it cannot cancel. `transfer`, `transfer_blocking`, `copy_between` and `run` are unchanged and call the new ones with a no-op. The copy and the read-back are now `persistant_kv::copy::copy_all_with_progress`; errors are still scrubbed of endpoint secrets here and `TransferError` and `TransferReport` are unchanged. Dependency: `persistant` 0.14.3 -> 0.16.4 (its 0.15 and 0.16 changes are an owner-only file mode, a value ceiling and a breaking `Leaf` list, none of which we use). Tests: four new in `tests/known_bad_transfer.rs`, three mutations each fail one or two of them (verify reported as copy; total dropped; `count_first` ignored). The TUI and GUI still show a spinner; wiring them is the next slice. All crates move to 0.6.7.

## 0.6.6

- Docs only: the HANDOFF wait line is in the exact `WAIT: <event> | check: <command> | wake: <RFC3339 UTC>` format. All crates move to 0.6.6.

## 0.6.5

- Docs only: HANDOFF records the wait for persistant 0.16.2 (row 7) with its check and wake-up. All crates move to 0.6.5.

## 0.6.4

- Docs only: HANDOFF rewritten as current state (0.6.3 published, rows 29 and 32 done, no unblocked row, Synapse-only messaging). All crates move to 0.6.4.

## 0.6.3

- Docs only: internal notes. All crates move to 0.6.3.

## 0.6.2

- Dependency: `persistant` 0.12.3 -> 0.14.3 (root optional dependency, `configurant-gui`, `configurant-tui`), read against persistant's CHANGELOG for 0.13 and 0.14. The 0.14.0 gate change (a probe-less `yes` row is no longer on) and the blob-stream additions do not reach us: we call neither `Matrix::lookup`, `enabled` nor `Matrix::parse`, and use only the registry's providers and `explain`. `capant` moves 0.0.7 -> 0.1.0 as persistant's own dependency. No source change; the full workspace test run with all features passes. All crates move to 0.6.2. **First published since 0.5.x: includes 0.6.0 (Breaking, `configurant-web` session path) and 0.6.1, which were never published.**

## 0.6.1

- Test only: `configurant-scan`'s real-rust-analyzer test failed once on the Windows runner with "report run failed with code Some(2)" and passed on a rerun of the same commit. Exit code 2 is the binary's PARTIAL report (the server left some calls unresolved), so the failure was rust-analyzer's, but the message did not say so. The test now fails with a fixed label for each case (PARTIAL, any other failure, a clean report without both variables, a failed `--accept --write`) and prints no output. Behaviour of the binary is unchanged; the cause of the one partial report on the runner is not found. All crates move to 0.6.1.

## 0.6.0

- **Breaking (HTTP surface of `configurant-web`; pre-1.0 so the second number):** the session cookie `cw` is gone (ROADMAP row 32). `configurant-web` 0.5.46 was published on 2026-10-31 with the session in a cookie; browsers send a cookie to every port of the same host, so a hostile server on another local port could have received it. The launch token is now swapped once for a random session path, `/s/<session>/`, and every route is under it: `/s/<session>/` (the page), `event`, `style.css`, `api/view`, `api/event`. Routes at the root (`/event`, `/api/view`, `/api/event`, `/style.css`) are no longer served; anyone who built on 0.5.46's endpoints must take the session segment from the `Location` of the launch address's `303`. Nothing sets a cookie. The Rust API (`Web::start`, `launch_url`, `addr`, `idle_timeout`, `finished`) is unchanged. `Host`, `Origin`, content-type, launch-token, size, policy-header and secret tests are kept and re-aimed. New tests: a session path from another run is refused, the old root routes are gone, the pages link relative, no response sets a cookie. Residual, written down in `docs/BROWSER-WIZARD.md` "Known limit": the session address stays in the browser history for the run. All crates move to 0.6.0 (one number).
## 0.5.47

- Docs only: ROADMAP row 29 reads done (`configurant-web` 0.5.46 published), row 32 no longer blocked; HANDOFF rewritten as current state. All crates move to 0.5.47.

## 0.5.46

- Fix (test only): `a_post_body_over_the_limit_is_refused` failed on the Windows runner (`ConnectionAborted`, os error 10053). The server answers 413 and closes while the client is still writing the over-limit body, and the HTTP client's send then errors; with an 8 MiB body that happens every time (reproduced, 20 of 20). The test now writes the post by hand: a 413 status line, or a hang-up (reset, abort or broken pipe, and no other error kind), counts as refused; it also checks that nothing changed and that a normal post on the same server still gets its 303. Raising the limit to 1 MiB makes it fail. The server is unchanged. All crates move to 0.5.46.

## 0.5.45

- Docs only: internal notes. All crates move to 0.5.45.

## 0.5.44

- Docs only: internal notes. HANDOFF rewritten as current state (row 29 built, crate awaiting publish, row 32 open). All crates move to 0.5.44.

## 0.5.43

- `configurant-web` slice c: the `web_wizard` example program (`<schema> --file <config>`, prints one address, writes only after the review is confirmed) with a demo schema, and a README whose complete `main` is the hello path (`cargo add`, run, open the address). The README's Early notice is gone and it describes the JSON endpoints. A fresh-eyes trial of the packaged crate is in the PR. ROADMAP row 29 reads built. All crates move to 0.5.43.

## 0.5.42

- `configurant-web` slice b: `GET /api/view` and `POST /api/event`, the wizard's own `view::Event` as JSON through the same actor, cookie, `Host`/`Origin` checks and policy headers as the pages. A refused event is `422` with the library's message; a body that is not an event is `400` listing the events (no value quoted); a field an event does not take is refused (serde lets it through on a unit variant, so `parse_event` checks it); a non-JSON content type is `415`. A secret is not settable and appears in no answer. A test walks the same script through the form and through JSON and requires byte-identical files. Each check shown to bite by mutation. Docs: "The JSON endpoints" in `docs/BROWSER-WIZARD.md`. All crates move to 0.5.42.
## 0.5.41

- New crate `configurant-web` (ROADMAP row 29, slice a): the schema wizard as plain HTML pages served on loopback by HTTPAnt 0.5.19, for one visitor and one run. One thread owns the `Wizard`; a form post becomes the library's own events; the file is written after the review is confirmed, `<file>.bak` first. Safety rules, each with a known-bad test shown to bite by mutation: loopback bind only, a one-time launch token swapped for an `HttpOnly; SameSite=Strict` cookie, `Host` and `Origin` checks, a policy header set (no script, no outside resource, no framing), a post-size limit, an idle stop, HTML escaping, and no text box or echo for a secret. `docs/BROWSER-WIZARD.md` records which HTTPAnt claims were verified against 0.5.19. Core: `Wizard::plain` (the value in force as plain text, a secret as `<redacted>`). Core: `edit::save_with_backup`, the one save function (`<file>.bak` first, refused if the backup exists) that the terminal and window front ends now call instead of their own copies. Known limit written down (the session cookie is not port-scoped; ROADMAP row 32). The JSON endpoint, the example and the fresh-eyes trial are the next slices. All crates move to 0.5.41.

## 0.5.40

- Dependency: `persistant` 0.11.7 to 0.12.3 (crates.io latest; CireSnave's rule that every dependency is at its latest version). 0.12.0 changes the wording of the unmet-need text in `Choice.reason`; no test or doc of ours pins that text, and the full test run passes. Every other direct dependency was already at its crates.io latest. All crates move to 0.5.40.

## 0.5.39

- An unknown field or variant in a schema (or a mounted fragment) now ends the error with `(did you mean `x`?)` when a known name is close, e.g. `secrt` gives `secret`; a far-off name gets none, as before. The text is built in `SchemaError`'s `Display`, so the `Parse` variant is unchanged. All crates move to 0.5.39.

## 0.5.38

- Fix: `edit::Session::stage` now runs the modules' cross-key rules (`Module::validate_all`, interface version 2) over the values that would be in force, as a load does. Before, an editing session accepted a second port that collided with another key's (P5) and the next load refused the file. The refusal names the other key and never a value; a collision with a `secret` key leaks nothing. The loader and the session share one function. All crates move to 0.5.38.

## 0.5.37

- Docs only: `docs/BROWSER-WIZARD.md`, the design note for ROADMAP row 29 (browser renderer: options, recommendation, loopback safety rules, what is needed from HTTPAnt); row 29 points to it. All crates move to 0.5.37.

## 0.5.36

- Docs only: HANDOFF rewritten as current state (the lane is idle; every open row names its blocker). All crates move to 0.5.36.

## 0.5.35

- Docs only: ROADMAP gains a "Blocked on" column (every open row names its blocker: a board item, a lane or a dependency; row 31 says it has none beyond missing demand); rows 17 (0.5.33 published) and 30 (card `ready`) now read done. All crates move to 0.5.35.

## 0.5.34

- Docs only: ROADMAP rows 11 (modules) and 28 (plan executor) now read done with their PR numbers; HANDOFF refreshed after the 0.5.33 publish. All crates move to 0.5.34.

## 0.5.33

- Docs only: internal notes. ROADMAP row 19 updated. All crates move to 0.5.33.

## 0.5.32

- Docs only: HANDOFF refreshed after the paths module (0.5.31); row 11 is complete. All crates move to 0.5.32.

## 0.5.31

- The `paths` module (ROADMAP row 11, slice 4; `docs/MODULES.md` section 3), behind the new Cargo feature `paths`: `configurant::modules::paths::{Paths, Platform}`, registered under `provider = "paths"` on a `path` or `string`. Lexical only (no file, link or drive is looked at). T1: not empty, no NUL or control character, valid UTF-8. T2: `.within(root)` keeps the normalised path under the root (whole components, `..` resolved, case folded on Windows, relative values taken relative to the root). T3: `.relative()` / `.absolute()`. T4 (Windows rules): reserved device names with or without an extension, trailing dot or space, `< > : " | ? *`, drive-relative `C:x`, `\?\` and `\.\` prefixes, incomplete UNC. T5: `.file()` refuses a trailing separator, `.` and `..`. Rules follow a `Platform` (default: the host's; settable, so Windows rows are tested everywhere). `on_change` offers one `Mkdir` step for a new valid absolute `.directory()` value and never a removal or move. A refusal never quotes the path. 18 tests in `tests/known_bad_paths.rs`; 16 mutations proven to bite (see the PR). All crates move to 0.5.31.

## 0.5.30

- Docs only: HANDOFF refreshed after the logging module (0.5.29); next is `paths`. All crates move to 0.5.30.

## 0.5.29

- The `logging` module (ROADMAP row 11, slice 3; `docs/MODULES.md` section 4), behind the new Cargo feature `logging`: `configurant::modules::logging::{Logging, Level}`, registered under `provider = "logging"` on a `string` or `enum`. L1: a level is `off error warn info debug trace` in any case, a near miss (`inf`, `warning`) gets a `did you mean`. L2: a filter is comma-separated `target=level` directives (a target is a Rust path) plus at most one bare default level; an empty directive, a second default, a bare non-level word and a bad target are refused. L3: `.max_level(Level)` refuses a more verbose level in a bare level and in every directive. `.levels_only()` refuses a filter. `list_choices` returns the levels least to most verbose with a "what you see" reason, cut at the ceiling. The module changes no text and adds no dependency; a refusal quotes the token escaped and cut at 32 characters, and a `secret` key is `<redacted>`. 14 tests in `tests/known_bad_logging.rs`; seven mutations proven to bite (see the PR). All crates move to 0.5.29.

## 0.5.28

- Docs only: HANDOFF refreshed after ports slice 2 (0.5.27). All crates move to 0.5.28.

## 0.5.27

- Ports rule P5 and module interface version 2 (ROADMAP row 11, slice 2). New defaulted trait method `Module::validate_all(&[(&str, &Value)]) -> Vec<(String, String)>`, called once per load per registered module with the winning value of every key that names it; the loader turns each answer into `ConfigError::ModuleRejected` with the winning value's origin, redacted for a `secret` key. `INTERFACE_VERSION` is now 2 and new `MIN_INTERFACE_VERSION` is 1; the default `Module::interface_version()` stays 1 (a recompiled v1 module does not claim v2) and `Ports`, which implements `validate_all`, returns 2: a version 1 module still registers, a version 3 one is refused (new `Modules::names()`). `Ports` implements P5: two keys on the same port with overlapping hosts (same host without case, or a wildcard `0.0.0.0` / `[::]` / a bare int port) are each refused naming the other key, never a value; port 0 never collides. 10 new tests in `tests/known_bad_modules.rs`; two mutations proven to bite (loader call removed: 6 fail; wildcard overlap removed: 2 fail). Not done: `edit::Session` does not run `validate_all` yet. All crates move to 0.5.27.

## 0.5.26

- Docs only: HANDOFF refreshed after the ports module (0.5.25); next is row 11 slice 2 (interface v2, P5). All crates move to 0.5.26.

## 0.5.25

- The `ports` module (ROADMAP row 11, slice 1; `docs/MODULES.md` section 2), behind the new Cargo feature `ports`: `configurant::modules::ports::Ports`, registered under `provider = "ports"`. P1: an `int` port is 1 to 65535 (`0` only with `.allow_zero()`). P2: a `string` is `host:port` or `[v6]:port` with an IP literal or a DNS name (labels of 1 to 63, no leading or trailing `-`, 253 in all); a name of only digits and dots must be a valid IPv4 address. P3: a port below 1024 is refused unless the schema key declares the new optional field `privileged = "<reason>"` (valid only with `provider = "ports"`; empty is a schema error; shown by `help` and `explain`, new `Explanation::privileged`). P4: a refusal names the key and the rule and never quotes the value (a `secret` key's whole reason is `<redacted>` as for every module). `.suggest(&[..])` makes `list_choices` offer ports; it never probes. New defaulted trait method `Module::validate_for(&ValueDef, &Value)` (calls `validate` unless overridden; the interface stays version 1, every existing module is unchanged). 22 tests in `tests/known_bad_modules.rs`; six mutations proven to bite. P5 (two ports must not collide) is slice 2. First customer: `synapsed` `listen.addr` (`127.0.0.1:7920`), adopted by the Synapse lane in a latest-deps bump. All crates move to 0.5.25.

## 0.5.24

- Docs only: `docs/MODULES.md`, the design for ROADMAP row 11 (ports, paths, logging modules): what a project declares, the loader rules with a negative control each, the first customer of each, and slice 1 = ports (P1 to P4, no interface change). Nothing built. All crates move to 0.5.24.

## 0.5.23

- Docs only: HANDOFF refreshed after the 0.5.22 publish. All crates move to 0.5.23.

## 0.5.22

- Docs only: internal notes. All crates move to 0.5.22.

## 0.5.21

- Plan executor, part c (ROADMAP row 28): `Executor::undo(confirmed_hash)` reverses the steps that ran, last first, bound to the plan hash, and goes on past one it cannot undo. New `Undo::Remove { path }`: a file is removed only while it still holds exactly what the step wrote (`Left(Failure::Changed)` otherwise), a directory only while it is empty (`NotEmpty`), and only for the path the step itself made (`NotOurs`), so a data store is never dropped; a plan whose undo would remove a declared root is refused (`Problem::IsRoot`). `UndoReport` lists each step as `Undone`, `ForwardOnly`, `NotApplied`, `Left(..)` or `Failed(..)`; `complete()` is true only if every step that ran was reversed. An undone step is pending again, so the plan can run again. Services go through `Host::service` (down for an undo `Action`). `StepAction`, `Check`, `Content` and `Undo` are `#[non_exhaustive]`. 11 tests in `tests/known_bad_exec_undo.rs`; mutations proven to bite (see the PR). SECURITY.md: "Supported versions" now says the latest line gets fixes, an older line only when the backport is small, and no support period is promised (CireSnave, 2026-10-29). All crates move to 0.5.21.

## 0.5.20

- Plan executor, part b (ROADMAP row 28). `Executor::new(plan, host, state_path).run(confirmed_hash, approved_overwrites)` applies a plan: refused unless the hash is the plan's (nothing changes); each step is check, apply, verify; the state file (TOML: plan hash, step ids, `pending|applied|verified|failed`, no values) lets the next run skip verified steps, stop at the first failure and resume there, and a state file for another plan is refused. Paths are checked again on the real filesystem (symlinks and junctions followed) and must stay in the roots; a target that is a symlink is not written through; an existing file with different content is replaced only for a step id the front end approved. `Host` trait: `secret`, `content` (checked against its hash), `owner_only_acl` (Windows: a secret file is written only if the host reports an owner-only ACL, else `Failure::AclRequired`, never downgraded) and `service` (declines by default). A secret goes only to a child environment variable or a file created 0600 on Unix; command output is discarded; a `Failure` carries no value and no host message. Programs run with no shell, no stdin, and are killed at their timeout. `Secret` has a redacted `Debug`. 14 tests in `tests/known_bad_exec_run.rs`; seven mutations proven to bite (hash binding, resume skip, real-path check, overwrite approval, ACL rule, timeout, content hash). The symlink-target test runs on Unix only, so CI proves that one. `describe()` now lists a `Run` step's environment in a separate `env` field instead of appending it to `command`; `Host::content` has a default (`None`). Undo and real service control are part c. All crates move to 0.5.20.

## 0.5.19

- Plan executor, part a (ROADMAP row 28, `docs/PLAN-EXECUTOR.md`). New `configurant::exec`: `Step` (`Mkdir`, `WriteFile` with `Content::{Inline,Hash,Secret}`, `Run` with argv only, `Service`) with `check`, `verify` and `undo`; `ExecPlan::new(roots, steps, secrets)` validates (declared roots, no `..`, unique ids, inline text at most 64 KiB, SHA-256 shape, mode, timeout, names) and refuses a plan that contains any known secret value in a title, path, argv, environment literal, inline content or service name. The error names the step and field, never the value. `ExecPlan::hash()` (SHA-256 of the canonical plan) and an inert `describe()` (create / overwrite / unchanged / conflict, secrets shown as `<redacted ref NAME>`, a note that modes are advisory on Windows and that some steps are forward-only). `ActionKind::Step` carries a step in a module `Plan` and `ExecPlan::from_plan` collects them. Nothing runs yet (parts b and c). New dependency: `sha2`. 16 tests in `tests/known_bad_exec.rs`, five mutations proven to bite; a doctest. All crates move to 0.5.19.

## 0.5.18

- Hub card flipped to `ready` (ROADMAP row 30) after a fresh-eyes trial of the PUBLISHED 0.5.16 crate: the README snippet compiled and ran unchanged. README fixes from that trial: status line said 0.0.x; docs links are absolute (they broke on crates.io); `cargo install configurant` and the sibling crates are named; the schema value fields are listed; the `Settings` snippet says what it is. New test `the_readme_snippet_is_the_example` fails if the README hello-world drifts from `examples/quickstart.rs`. All crates move to 0.5.18.

## 0.5.17

- Docs only: `docs/PLAN-EXECUTOR.md`, the design for ROADMAP row 28. Steps as data (`Mkdir`, `WriteFile`, `Run` with argv only, `Service`) with check, verify and undo; `Executor` with an inert `describe()`, `run(confirmed_hash)` bound to the plan hash with a resumable state file that holds no values, and `undo()`. Three PRs. Nothing is built; three questions are open for the PM.

## 0.5.16

- Docs only: internal notes. All crates move to 0.5.16.

## 0.5.15

- Step engine, part b (ROADMAP row 26, `docs/STEP-ENGINE.md`). New `configurant::wizard`: `Wizard` wraps a `view::Driver` and walks `Schema::effective_steps()`. New events `next`, `back` and `goto { step }` (a plain `Driver` refuses them); a step whose `when` does not hold is skipped both ways and `goto` only returns to a step already reached; `confirm` works only at the review. `View.wizard` (`WizardView`: the step list as `done`/`current`/`todo`/`hidden`, the current step's title, intro and keys, `can_back`, `can_next`, `at_review`, a one-time `note`). `WizardState` (step ids only, never a value) is serialisable and `Wizard::resume` continues from it; a stale step id starts at the first step with a note. `Session::plain(key)` gives a value as plain text (no quotes; a secret is `<redacted>`) for a `when` to compare. A `required` value is already guaranteed by load, so `next` refuses only at the review (`docs/STEP-ENGINE.md` corrected). 9 tests in `tests/known_bad_wizard.rs` (the visibility check proven to bite by mutation: 5 fail) and a doctest. All crates move to 0.5.15.

## 0.5.14

- Step engine, part a (ROADMAP row 26, `docs/STEP-ENGINE.md`). A schema may declare `[[step]]` entries (`id`, `title`, `intro`, `keys`, optional `when`); `when` is one data test on a value, `equals`, `not_equals` or `set`, read as text. `Schema::effective_steps()` gives the order a wizard walks: the declared steps then a final "More settings" step with every unlisted value, or, with no `[[step]]`, one step per form section. `Step::visible(lookup)` decides a step by data alone. New `Step`, `When` and `SchemaError::{BadStepId, DuplicateStep, EmptyStepTitle, StepUnknownKey, StepKeyTwice, BadWhen}`: a step naming an unknown key or a table, a key in two steps, an empty title, a bad or repeated id, and a `when` that reads an unknown key or makes zero or several tests are refused. 9 tests in `tests/known_bad_steps.rs` (the `not_equals` test proven to bite by mutation). Part b (`Wizard`, `next`/`back`/`goto`, `View.wizard`, resume) is next. All crates move to 0.5.14.

## 0.5.13

- Docs only: `docs/STEP-ENGINE.md`, the design for the step engine (ROADMAP row 26): `[[step]]` in the schema, `when` as data, `next`/`back`/`goto` events, `View.wizard`, resume by step id, one step per section when none are declared. Nothing built. All crates move to 0.5.13.
## 0.5.12

- Form projection (ROADMAP row 23). `View` now groups the fields for a form: `sections` (title and keys, in order of first appearance, schema order inside) and `file_only` (the tables and maps only a configuration file can set, with their descriptions, so a form says where to edit them). New schema keys on a `[[value]]`: `section` (the title; default the key's first segment, or `General`) and `advanced` (a form may fold it away); an empty `section` is refused (`SchemaError::EmptySection`) and a fragment override may not set either. `edit::Field` and `view::FieldView` carry `section` and `advanced`; `Session::file_only()`. The grouping carries keys only, never a value. 6 tests in `tests/known_bad_form.rs` (the section override proven to bite by mutation). All crates move to 0.5.12.
## 0.5.11

- Schema fragments (ROADMAP row 22, `docs/SCHEMA-FRAGMENTS.md`). `Schema::parse_with(text, &[Mount::new(name, fragment)])` adds a library's options under the mount name: a fragment is a schema with `[fragment]` (name, version, summary, schema_version) instead of `[project]`, and its `[[value]]`, `[[table]]` and `[[map]]` keys are written relative to the mount. A declared `env` becomes `<env_prefix><MOUNT>_<ENV>` and a `flag` becomes `--<mount>-<flag>`. The application may restate a mounted value to change its default and wording only (`SchemaError::MountOverride` otherwise); a mounted secret stays secret. New `Mount`, `SchemaError::{DuplicateMount, FragmentParse, MountOverride}`; `Schema::parse` is `parse_with(text, &[])`. A fragment with migrations is refused for now (new ROADMAP row 31). 13 tests in `tests/known_bad_fragments.rs` (two mutations proven to bite). All crates move to 0.5.11.
## 0.5.10

- Serialisable view-model (ROADMAP row 21): new `configurant::view`. `Driver` owns an `edit::Session`; `Driver::view()` returns `View` (every field with prompt, example, hint, choices, current and staged value, plus the review: changes, restart keys, plan actions) as plain `Serialize` data, and `Driver::apply(Event)` takes `Event::{Set, Unset, Confirm}` (`Deserialize`, JSON `{"event":"set","key":..,"text":..}`) and returns a `Reply` (new view, `refused` with the named error, `confirmed`). A secret stays `<redacted>` and cannot be set; a refused event changes nothing; an empty review cannot be confirmed; `take_confirmed()` hands the host the `Confirmed` once, to write and execute (the view-model writes nothing). No new runtime dependency (serde was already one); `serde_json` is a dev-dependency. 8 tests in `tests/known_bad_view.rs` (the confirm guard proven to bite by mutation). All crates move to 0.5.10.

## 0.5.9

- Row 20 finished: a `[[value]]` may also carry `hint`, one short sentence of help for the person answering (where to find the value, what to avoid). `edit::Field::hint`; `help` shows `[hint: ...]`; the TUI detail line and the GUI detail and edit panels show it. An empty hint is refused (`SchemaError::EmptyHint`). 2 more tests in `tests/known_bad_prompts.rs`. All crates move to 0.5.9.

## 0.5.8

- Easy-gate (EXPECTATIONS 6.24): `README.md` opens with a 10-line hello-world, which is `examples/quickstart.rs` and is run by `tests/quickstart_example.rs`; `easyants-card.toml` is the hub card read by ThinkersJournal/easyants, `not-ready` ("Early release, not ready") until the fresh-eyes trial has run and the example is checked against the published crate. All crates move to 0.5.8.

## 0.5.7

- Plain-language prompts (ROADMAP row 20). A `[[value]]` may carry `prompt` (the question a wizard asks) and `example` (a sample as it would be typed). `ValueDef::question()` gives the prompt, else the description; `edit::Field` has `prompt` and `example`; `help` shows `[example: ...]`; the TUI detail line and the GUI detail and edit panels show the prompt and the example. An example must pass the same checks as a default (type, min/max, choices: `SchemaError::BadExample`), a secret may not have one (`SecretWithExample`, and the error does not echo it), and an empty prompt is refused (`EmptyPrompt`). 7 tests in `tests/known_bad_prompts.rs`. All crates move to 0.5.7.

## 0.5.6

- Docs only: `docs/SCHEMA-FRAGMENTS.md`, the design for a library shipping its own options as a feature-gated schema fragment that an application mounts (proposed, nothing built), and ROADMAP rows 20-29 in the order the PM's wave 0 asked for (prompts and view-model first, then fragments, form projection, step engine). All crates move to 0.5.6.

## 0.5.5

- Dependencies: `persistant` 0.9.28 -> 0.11.7 in the core crate, `configurant-tui` and `configurant-gui` (CireSnave: all dependencies on their most recent versions); `unisql` follows to 0.27.10 and `capant` 0.0.7 joins the lock. No source change was needed; the workspace builds and all tests pass with `--all-features`. All crates move to 0.5.5.

## 0.5.4

- Docs only: ROADMAP row 5 (`Needs` schema field) shows its ruling, flags only (PM 2026-10-25); it still read "open, needs a PM call".

## 0.5.3

- GUI: Up and Down move between the value rows (egui's focus navigation already did; the selection and the detail pane below did not follow it, because the row selected itself only on the frame it gained focus). The focused row is now the selected row, so the detail pane shows the value the arrows landed on. Down from the last row goes on to the controls below, as Tab does (`docs/GUI.md` says so). 1 new test in `crates/configurant-gui/tests/app.rs` (red before the fix at the detail-pane assertion). All crates move to 0.5.1.

## 0.5.2

- Docs only: internal notes. All crates move to 0.5.2.

## 0.5.0

- **Breaking** (public types, second number moves pre-1.0): `ValueDef::min` and `max` are `Option<Bound>` (was `Option<f64>`), and `ConfigError::OutOfRange`'s `min` and `max` are `Option<Bound>` too. `Bound` is new and exported: `Int(i64)` for a bound written as an integer, `Float(f64)` otherwise; it implements `Display`. An `int` value is now compared exactly: before, a bound or value above 2^53 was rounded to f64, so `min = 9007199254740993` accepted `9007199254740992` and `max = 9007199254740992` accepted `9007199254740993`; `min > max` is also exact. A float bound on an `int` still works (`min = 1.5` refuses 1, accepts 2). Schema files need no change; only Rust code that reads `ValueDef::min`/`max` or matches `OutOfRange`'s bounds does (migration: match on `Bound`, or print it). 5 tests in `tests/known_bad_int_bounds.rs`, 4 of them red on 0.4.0. All crates move to 0.5.0.

## 0.4.0

- **0.3.0 was never published to crates.io**: this release is the first on crates.io after 0.2.34 and carries the 0.3.0 Breaking change below as well (backslash escapes in env/CLI list text). Read the 0.3.0 entry too when upgrading from 0.2.x.
- **Breaking** (the second number moves, pre-1.0; PM ruling 2026-10-25): a schema default is now checked by its value's module at load, like a value from any other layer. A default that its registered module rejects fails the load with `ConfigError::ModuleRejected` naming the key (origin `Default`), even when a higher layer overrides it. Schemas that loaded before can now fail, and only these: a value with a `provider` whose schema `default` that provider's module rejects, loaded with that module registered. With no module registered a default still loads unchecked, as before (a front end that offers only some modules is unaffected). Migration: fix the default, or the module's `validate`. 3 tests in `tests/known_bad_default_module.rs`; skipping the check makes 2 of them fail. All crates move to 0.4.0.

## 0.3.0

- **Breaking** (the second number moves, pre-1.0; PM 2026-10-25): list text from the environment or the command line reads backslashes differently. Inputs that change, and only these: a value containing `\,` (was a backslash ending one item, then a split; now a literal comma inside the item) and a value containing `\\` (was two backslashes; now one). A lone backslash anywhere else, such as `C:\data`, is unchanged. Migration: to keep a literal backslash before a split, write `\\,`; to keep two literal backslashes, write `\\\\`. Files (TOML arrays) are unaffected.
- A list value from the environment or the command line can hold a comma: `\,` is a literal comma and `\\` a literal backslash (so `a\\,b` is `a\` and `b`). Any other backslash stays as written, so `C:\data,D:\more` is unchanged; only a backslash directly before a comma, or doubled, reads differently than before (ROADMAP row 14, PM ruling 2026-10-25). Files are unaffected (TOML arrays). 5 tests in `tests/known_bad_list_text.rs`, the escape arm shown to bite by narrowing it. All crates move to 0.3.0.

## 0.2.34

- `configurant-secrets` gains the `file` source, `FileSource` (`source = "file:<name>"`; CireSnave 2026-10-25, PM board 277): the directory comes from `CONFIGURANT_SECRETS_DIR` (`FileSource::from_env`), the reference must be a bare file name, at most 64 KiB of UTF-8 with one trailing newline removed, a symlink is followed only if it stays inside the directory, and on Unix a file with any group or other permission bit is refused. Windows has no permission check (stated in `docs/SECRET-SOURCES.md` section 4a). No path, content or OS message reaches an error.
- `SecretSource::check_reference` (default accepts) and `ResolveError::BadReference`: a malformed reference is refused by `resolve` before any read, even when the environment sets the key. `SourceFailure::Invalid` (too large, not text). Both enums are `#[non_exhaustive]`, so this is not breaking.
- 9 new tests (7 run on Windows; the permission and symlink tests run on Unix) in `crates/configurant-secrets/tests/file_source.rs` (traversal, oversize, bad permissions, symlink out of the directory, missing file, UTF-8, the canary in no error, `explain` and `Debug`). All crates move to 0.2.34.

## 0.2.33

- Docs only: `docs/SECRET-SOURCES.md` lists the slices after 2 (3 `file` source, proposed; 4 SecretAnt adapter, held; 5 publish), the rules a `file` source must meet, what is not planned and why, and the open decision whether to build it. All crates move to 0.2.33.

## 0.2.32

- Second customer schema: `examples/synapsed.toml` (the Synapse daemon: home, listen address, mailbox store id + endpoint, launch and alert roles; environment names as `synapsed` reads them at origin/main) with `tests/customer_synapsed.rs` (7 tests; the module-absent refusal was shown to bite by removing `provider`). Tests and an example only; no library change. All crates move to 0.2.32.

## 0.2.31

- Docs only: `docs/PRIOR-ART.md` rewritten as a reviewed table (adopt / differ, source, licence, how each was checked;
  corrects the note that figment has no provenance report: it has `find_metadata` and error origins). `ROADMAP.md` gains
  the doc-to-roadmap audit (18 rows). Stale "later / not built" statements corrected in `README.md`, `DESIGN.md`,
  `GUI.md`, `TRANSFER.md`, `TRANSFER-UI.md`. All crates move to 0.2.31.

## 0.2.30

- CI only: the advisory `portfolio` job is repinned from `d14a22b6` to coderipper `ee9c3950` (0.9.24). `CLAUDE.md` no longer
  says lanes cannot push. No behaviour change. All crates move to 0.2.30.

## 0.2.29

- CI only: the advisory `portfolio` job is repinned from `30e012b7` to coderipper `d14a22b6` (installs coderipper 0.9.14; the
  old pin installs 0.9.6). No behaviour change. All crates move to 0.2.29.

## 0.2.28

- CI only: the advisory `portfolio` job is repinned from a48fc6cc to coderipper `30e012b7`. No behaviour change. All crates
  move to 0.2.28.

## 0.2.27

- Lint suppressions: all 11 `#[allow]` now carry a `reason = "..."` (3 in source, 8 `dead_code` in `tests/known_bad.rs`),
  clearing the CodeRipper `lint-suppression` row from `ROADMAP.md`. New `.coderipper.toml` waives SUP-002 and SEC-006 for
  RUSTSEC-2026-0370, -0371 and -0372 (unmaintained `zvariant`, `zbus_names`, `zvariant_derive`, reached only by
  `configurant-gui` through `eframe` -> `accesskit_unix`; PM ruling), each with its reason; the sweep reports no findings and
  6 waived. No behaviour change. All crates move to 0.2.27.

## 0.2.26

- Licence: the `LICENSE-MIT` holder line in the root and in every crate now reads "Copyright (c) 2026 The
  configurant contributors" (was a person's handle; CireSnave's ruling on board 263). Thinker's Journal Inc. waits
  for confirmed company ownership. The CodeRipper `licence` row leaves `ROADMAP.md`. All crates move to 0.2.26.

## 0.2.25

- Secret sources, slice 2: a secret's `source` reference (never the value) is shown where the secret is described.
  `describe`/`help` adds `[source: vault:ENTRY]`; `Explanation::source` and its text add the same; `edit::Field::source`
  carries it, and the TUI and GUI show it and say a secret comes only from its environment variable or its secret
  source; `configurant check` lists each secret that names a source and says this binary has none built in. All
  crates move to 0.2.25.

## 0.2.24

- Secret sources, slice 1 (design: `docs/SECRET-SOURCES.md`). New crate `configurant-secrets`: the `SecretSource`
  trait, `Sources`, `SecretValue` (wiped on drop, shows nothing), `resolve` (every failure reported, a bounded
  wait, a key the environment sets is not fetched) and `Resolved::into_loader`. Core: a `secret` value may declare
  `source = "<source>:<reference>"` (`SchemaError::SourceOnNonSecret`, `BadSource`), `Loader::resolved`,
  `Layer::Source`, `ORDER_WITH_SOURCES` (default < file < source < environment < command line; `DEFAULT_ORDER` is
  unchanged and has no source layer) and `Origin::Source`. No real source ships; a file, the command line and a
  default still cannot carry a secret. CI: the advisory portfolio job moves to coderipper a48fc6c. All crates
  move to 0.2.24.

## 0.2.23

- Docs only: `docs/SECRET-SOURCES.md`, the design for secret-source modules (what a source is, how it composes with
  the vault, SecretAnt and PersistAnt, ten rules each with a negative control, the four decisions taken); the
  README states the key check's known limits, including a key read through a helper function. All crates move to
  0.2.23.

## 0.2.22

- The compile-time key check: `configurant::keycheck` (`check_source`, `check_dir`, `Report`, `UnknownKey`) and the
  `configurant keys <schema> <dir>` subcommand find Rust code that asks for a key the schema does not define
  (`.get::<T>("k")`, `.value("k")`, `.rows("k")`, `.explain("k")`), with file, line and a did-you-mean. It reads
  source text and writes nothing; computed names are counted, not guessed; comments and `target/` are skipped;
  exit 1 on an unknown key. Usable from a `build.rs` (call `check_dir`, panic on `!report.unknown.is_empty()`).
  All crates move to 0.2.22.

## 0.2.21

- CI: the advisory `portfolio` job moves to coderipper commit 789b012 (Windows runner bash fix). `ROADMAP.md`: the
  SUP-002 row names itself a waiver candidate. No code change. All crates move to 0.2.21.

## 0.2.20

- `ROADMAP.md`: one row per rule the advisory CodeRipper check reports (SUP-002, SEC-006, licence, lint-suppression),
  each checked. No code change. All crates move to 0.2.20.

## 0.2.19

- CI: an advisory `portfolio` job (the CodeRipper portfolio check, pinned by commit). It is not a required check.
  No code change. All crates move to 0.2.19.

## 0.2.18

- Migrations gain a lossless `drop`: `{ op = "drop", key = "legacy.mode", value = "compat" }` removes the key only
  while it holds exactly that string (empty parent tables go too, comments elsewhere survive), refuses any other
  value or a non-string with a named error that never shows the value (`MigrateError::DropMismatch`, `WrongType`),
  and carrying back writes `legacy.mode = "compat"` again (refused if the key holds something else). A file that
  never had the key gains it when carried back. New `Op::Drop` (the enum is `non_exhaustive`). All crates move
  to 0.2.18.

## 0.2.17

- `configurant-gui` "Add from scan" (scan assist slice 3, GUI), behind the Cargo feature `scan` (off by default).
  Build with `--features scan` and run `configurant-gui <schema> --file <config> --scan <project dir>`
  (`--scan-server`, `--scan-wait`): the "Add from scan" button runs the scan on a worker thread, lists the
  proposals as checkboxes with a PARTIAL banner when the language server could not resolve every call, "Review the
  ticked entries" shows what will be added, and "Write the schema" saves `<schema>.bak` and rewrites the schema.
  A failed scan is shown and changes nothing; a secret is proposed with no default and none is ever drawn; the
  button is refused while edits are staged. The session keeps the old schema, so it asks for a restart to edit
  the new values. Library: `App::with_scan`, `App::scanned`, `App::schema_written`, `Effect::Scan`,
  `Effect::WriteSchema`, `ScanSetup`, `ScanJob`. All crates move to 0.2.17.

## 0.2.16

- Dependencies to latest: persistant 0.9.10 to 0.9.28 (all three manifests), plus `cargo update` of the lockfile
  (unisql 0.25, uuid 1.29, icu 2.4, cc 1.10 and others). No code change. `generic-array` and `pest*` stay behind
  latest because other crates pin them. All crates move to 0.2.16.

## 0.2.15

- `configurant-tui` "Add from scan" (scan assist slice 3, TUI first), behind the new Cargo feature `scan`
  (off by default; the GUI follows). Build with `--features scan` and run
  `configurant-tui <schema> --file <config> --scan <project dir>` (`--scan-server`, `--scan-wait`): key `a` runs
  the scan on a worker thread, lists the proposals with a PARTIAL banner when the language server could not
  resolve every call, Space ticks, Enter shows the entries to be added, and `y` writes the schema after saving
  `<schema>.bak`. A failed scan is shown and changes nothing; a secret is proposed with no default and none is
  ever drawn; the key is refused while edits are staged. The session keeps the old schema, so it asks for a
  restart to edit the new values. Library: `App::with_scan`, `App::scanned`, `App::schema_written`,
  `Effect::Scan`, `Effect::WriteSchema`, `ScanSetup`, `ScanJob`. All crates move to 0.2.15.

## 0.2.14

- `configurant-scan --server-arg ARG` (repeatable) passes arguments to the language server command. The
  binary's exit code 2 (PARTIAL) and its server-start error are now tested against a fake stdio language server
  (`examples/fake_lsp.rs`, built by `cargo test`/`cargo build --all-targets`), not only the real rust-analyzer.
  All crates move to 0.2.14.

## 0.2.13

- `configurant-scan` binary (scan assist slice 2): `configurant-scan <schema> --root <dir>` lists the
  environment variables a Rust project reads that its schema lacks, with their guessed key, type, literal
  default (never for a secret) and sites, plus reads with a computed name, key clashes and calls the project
  resolves to its own `env::var`. It exits 2 and prints PARTIAL when rust-analyzer could not resolve every call,
  1 on an error (no schema, no server). `--accept ENV` (repeatable) prints the schema with those proposals
  added; with `--write` it saves `<schema>.bak` first. New in the library: `Proposals::report` and
  `Proposals::accept`. It is a separate binary rather than `configurant scan` because the scan crate depends on
  `configurant`, so the core binary cannot depend on it. All crates move to 0.2.13.

## 0.2.12

- New crate `configurant-scan` (slice 1 of scan assist, `docs/SCAN.md`): finds the environment variables a Rust
  project reads (`std::env::var`, `var_os`, `env!`, `option_env!`) and proposes schema entries. Candidates come
  from the source text and rust-analyzer confirms each call resolves to `std::env`; a call it cannot resolve
  marks the result partial, a project-own `env::var` is rejected, a non-literal name is listed by location. A
  name that looks like a secret is proposed `secret` with no default, and the default seen beside it is dropped.
  It suggests only. Needs `lsp-bridge` 0.4 (0.2 built a non-URI `rootUri` on Windows, so rust-analyzer never
  loaded the project).
- Core: `configurant::schema_edit::add_value` appends one `[[value]]` to schema text with `toml_edit` (comments
  and layout survive), refuses a secret with a default, and returns text only when the result parses as a
  schema. Additive. All crates move to 0.2.12. CI installs `rust-analyzer` and `rust-src` for the one real
  rust-analyzer test.

## 0.2.11

- Design note `docs/SCAN.md`: scan assist (LSP) as an optional `configurant-scan` crate on `lsp-bridge`.
  Proposals are data, secrets are never shown, accepting one edits the schema text with `toml_edit`. No
  behaviour change; all three crates move to 0.2.11.

## 0.2.10

- `configurant-gui` runs the data transfer in a plan, the same flow as the TUI. "Write the file" on the review
  asks for the source and target endpoints (a path, `env:NAME` for a URL, nothing for `memory`), copies on a
  worker thread with a spinner, and writes the file only after the copy has read back equal. A failed copy
  writes nothing and keeps the staged edit. "Write without copying..." asks for a second confirmation and the
  result says `NOT COPIED`. New flags: `--require`, `--prefer`, `--min-durability` and `--endpoint ID=ANSWER`
  (a URL is refused and never echoed). `App::with_transfer`, `App::transferred` and `Effect::Transfer` are new
  (additive). All three crates move to 0.2.10.

## 0.2.9

- `configurant-tui` runs the data transfer in a plan. After the review's `y`, if the plan holds one
  `DataTransfer`, it asks for the source and target endpoints (a path, `env:NAME` for a URL, nothing for
  `memory`), copies on a worker thread with a spinner, and writes the file only after the copy has read back
  equal. A failed copy writes nothing and keeps the staged edit. `Ctrl-W` then `y` writes without copying
  (the result says `NOT COPIED`). New flags: `--require`, `--prefer`, `--min-durability` (the project's needs)
  and `--endpoint ID=ANSWER` (prefill; a URL is refused and never echoed).
- Core: `persistant::parse_endpoint` (a typed URL is refused without being echoed; a URL backend takes
  `env:NAME`), `PersistantModule::endpoint_spec`, `TransferJob` (feature `persistant-blocking`), and
  `PersistantModule` is now `Clone` + `Debug`. Additive. The GUI is the next PR. All three crates move to 0.2.9.

## 0.2.8

- Design note `docs/TRANSFER-UI.md`: running a transfer from the TUI and GUI (endpoints asked in the UI, URLs
  only as environment variable names, copy before write, an explicit write-without-copy). Docs only; all three
  crates move to 0.2.8.

## 0.2.7

- `PersistantModule::transfer` executes the `DataTransfer` plan: opens both backends through PersistAnt's
  registry, copies every record with the time to live it has left, then reads both sides back and compares
  them. The source is never changed, a non-empty target is refused (`TransferOptions::allow_existing` keeps
  what is there), a source that cannot report expiry is refused, and endpoint URLs and passwords are scrubbed
  from every error. `copy_between` does the same for two key-value backends you already hold;
  `transfer_blocking` (new feature `persistant-blocking`, Tokio `rt` only) runs it without a runtime of your
  own. Leases, blob and relational data are not copied and the report says so. Additive. All three crates move
  to 0.2.7.

## 0.2.6

- Design note `docs/TRANSFER.md`: how the PersistAnt module will execute a `DataTransfer` (copy then verify,
  TTL kept, secret endpoints never printed). Docs only; all three crates move to 0.2.6.

## 0.2.5

- `configurant-gui`: a window front end on egui (eframe 0.37, OpenGL backend, AccessKit on). A thin view over
  `edit::Session`, like the TUI: select a value, edit it (a bad value stays in the box with its error), review,
  confirm, and only then write `<file>.bak` and the file. Secrets are never held or drawn and have no edit box.
  Keyboard-only operation and accessibility labels are tested through the accessibility tree
  (`egui_kittest`); `docs/GUI.md` says what egui does and does not give. All three crates move to 0.2.5; the core
  is unchanged.
  The minimum Rust version rises from 1.94 to 1.95, which egui 0.37 requires.

## 0.2.4

- Arrays of tables and maps in the core. A schema declares `[[table]]` (key, description, `required`, `restart`,
  and `[[table.field]]` entries that are `[[value]]`s with a single-name key and no `env`, `flag`, `provider` or
  `secret`) and `[[map]]` (key, `value_type` of string, int, float, bool or path). A file sets them as `[[name]]`
  rows and as a table. Every row is checked (unknown key with suggestion, type, range, choices, required, field
  defaults) and errors name the row (`mount[1].guest`); a bad row means nothing of the array loads. They come from
  the file only: a secret is refused in a row or map by the schema, and no environment variable or flag reaches
  them. New: `Config::rows`, `Config::map`, `Schema::{tables, maps, table, map, all_keys}`, `Value::{Rows, Map}`,
  `ValueType::{Table, Map}` (both refused as a `[[value]]` type), `ConfigError::{EmptyMapKey, FileOnly}`;
  `explain`, `help` and `Config::deserialize` cover them. `edit::Session` refuses to stage them (`FileOnly`) and
  keeps them in the file untouched. Additive (the new enum variants are on `#[non_exhaustive]` types).
- `examples/antspawn.toml` now covers `[[mount]]`, `[[output]]` and `job.env`.

## 0.2.3

- First customer schema: `examples/antspawn.toml` describes an AntSpawn job spec (job, limits, needs) as data, no
  generated code; `tests/customer_antspawn.rs` loads real specs and refuses bad ones. Gap found: `[[mount]]`,
  `[[output]]` (arrays of tables) and `job.env` (a map) cannot be expressed yet and are refused as unknown keys.

## 0.2.2

- Front-end support in the core: `configurant::edit::Session` stages edits to a loaded `Config`. Each edit
  meets the rules a load does (type, range, choices, provider module); a secret is refused
  (`SecretInForbiddenSource`, new `Origin::Edit`); staging the value already in force is not a change.
  `Session::review()` shows the changes, the keys that need a restart and the modules' `Plan`; only
  `Review::confirm()` yields a `Confirmed`, the sole source of new file text (`file_text`, via `toml_edit`:
  comments and layout kept) and of the plan to execute. Nothing here writes a file or runs a plan.
- New crate `configurant-tui` (terminal front end, `ratatui` 0.30.2): `configurant-tui <schema> --file <f>`.
  Edit, review, `y` to confirm; saves `<file>.bak` first (refused if it exists). A `DataTransfer` in the plan
  is listed as NOT DONE: running one needs both endpoints, which this front end does not open.
- The repo is now a cargo workspace; CI builds, lints and tests `--workspace`.

## 0.2.1

- PersistAnt module, behind the new cargo feature `persistant` (off by default, so the core stays light;
  `persistant` 0.9.10 `registry`). `configurant::persistant::PersistantModule`: `list_choices` returns the
  backends this build offers for the project's needs (`Needs::required` = capability ids that must all hold,
  `Needs::order` = what matters most), best first, each with PersistAnt's reasons; `try_list_choices` says why
  when the list is empty; `validate` refuses a backend id nobody offers (with a suggestion) or, if the
  project's needs are configured, one that no longer meets them; `on_change` returns a `Plan` holding a
  `DataTransfer` between the old and new backend ids. The module owns no backend list and never opens a
  backend or copies data. CI now also builds, lints, tests and MSRV-checks with `--all-features`.

## 0.2.0

- Config-file migrations. A file carries a top-level `config_version`; the schema declares
  `[project] config_version = N` and `[[migration]]` steps (`from`, `to = from + 1`, `ops`). Operations are
  `rename` and a one-to-one `map_value`: every one is reversible, and nothing that drops information is
  offered. `Schema::migrate` / `Schema::migrate_back` return the new text (comments and layout kept) and
  the changes as key names only; they never write a file. Collisions and ambiguous values are named errors.
- `configurant migrate <schema> <file> [--from N | --to N] [--write]`: prints by default; `--write`
  saves `<file>.bak` first and refuses if it exists.
- The loader refuses a file whose `config_version` is older (`ConfigError::FileOutdated`, says to run
  `migrate`) or newer (`FileNewer`); a file with no version loads as before.
- **Breaking:** `config_version` is now reserved. A schema that declares an ordinary value with the key
  `config_version` (or `config_version.*`) no longer parses (`SchemaError::ReservedKey`), and a config file's
  top-level `config_version` is read as the file's version. Fix: rename that value in the schema (and in
  your files), e.g. `app_config_version`. The new variants and `Project::config_version` are additive (the
  types are `#[non_exhaustive]`).

## 0.1.0

- **Breaking:** new variant `ConfigError::Deserialize`; and `ConfigError`, `Origin`, `Layer`, `ValueType`,
  `Value`, `SchemaError`, `ModuleError`, `ExplainLine`, `Explanation`, `Project` and `ValueDef` are now
  `#[non_exhaustive]`, so later variants and fields are additive.
- `Config::deserialize::<T>()`: opt-in serde struct binding by dotted key; no codegen. A serde error that
  would quote a secret value is withheld (`ConfigError::Deserialize`, a new variant).

## 0.0.1

- Repository scaffold: CI (jobs build-test, msrv, deny, spdx), `deny.toml`, `CODEOWNERS`, `SECURITY.md`.
- Schema types and strict parser with self-checks; layering (default < file < env < CLI); validation with
  named errors (all reported); `explain`; secrets enforced; the module interface with `ChoiceList`.
- `configurant check|describe|explain`.
