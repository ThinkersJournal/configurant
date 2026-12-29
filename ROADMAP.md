# ConfigurAnt roadmap

Rows that come from the advisory CodeRipper check. Baseline: `coderipper sweep --no-config --profile extended
--workspace --all-features` 0.8.19 at main 9a87cf8 (the default `classic` profile reports nothing). One row per
failing rule; the only silencing is a waiver with its reason in `.coderipper.toml`.

| Rule | Count | Verdict | Row |
|---|---|---|---|


Waived 2026-10-24 (PM ruling): SUP-002 and SEC-006 for RUSTSEC-2026-0370, -0371 and -0372 (`zvariant`, `zbus_names`, `zvariant_derive`: unmaintained, no vulnerability, reached only by `configurant-gui` through `eframe` -> `accesskit_unix`), recorded in `.coderipper.toml`. Re-check on every `eframe`/`accesskit` bump. `cargo deny` does not list them, so `deny.toml` needs no ignore.

## Work named in the docs, audited against them 2026-10-24

Docs read: 10 (`README.md`, `docs/DESIGN.md`, `GUI.md`, `PRIOR-ART.md`, `SCAN.md`, `SECRET-SOURCES.md`, `TRANSFER.md`,
`TRANSFER-UI.md`, `C:\Projects\CONFIGURANT-SPEC.md`, the HANDOFF "Known gaps"). State: **open** (nobody holds it),
**held** (by whom), **done** (PR). Stale statements in five docs were corrected in the PR that added this table.

| # | Row | Source | State | Blocked on |
|---|---|---|---|---|
| 1 | Prior-art review with adopt/differ verdicts, sources, licences | spec "Prior art" | done: `docs/PRIOR-ART.md` (#34) | - |
| 2 | Synapse (`synapsed`) schema: storage id + endpoint, as `examples/synapsed.toml` + test; then hand the adoption PR to the synapse lane | spec "First customers" | done: #36 (schema + tests); adoption held by the synapse lane | - |
| 3 | Secret sources slice 3: list the slices after 2 and build the first that needs no SecretAnt | `SECRET-SOURCES.md` s4 | done: docs in #35; `file` source built in 0.2.34 (CireSnave 2026-10-25 "On decision 277: A"); SecretAnt adapter built as row 4 | - |
| 4 | SecretAnt adapter crate (`SecretSource` for SecretAnt) | `SECRET-SOURCES.md` s4 item 3 | done: `configurant-secretant` (`source = "secretant:<name>"`), against secretant 0.2.1 on crates.io | - |
| 5 | `Needs` schema field (today `--require`/`--prefer`/`--min-durability` flags) | `TRANSFER-UI.md` | done: ruled flags only, no `Needs` schema field (PM 2026-10-25) | - |
| 6 | `configurant transfer` command | `TRANSFER.md` s4 "only if wanted" | done (0.6.9; CireSnave 2026-11-07: the GUI, TUI and command line should offer the same functionality) | - |
| 7 | Transfer progress callback (a spinner only today) | `TRANSFER-UI.md` q4 | done (0.6.7 library, 0.6.8 TUI and GUI show "copying: N of M records" next to the spinner) | - |
| 8 | Check the GUI with a real screen reader (only the accessibility tree is tested) | `GUI.md` | done: the `screen-reader` CI job drives the window with NVDA and checks what it says; it found the review screen was silent (fixed) | - |
| 9 | GUI arrow-key navigation inside the value list | `GUI.md` "does not give" | done: arrows move the focused row, the detail follows (0.5.1) | - |
| 10 | Scan assist for Python/TypeScript (Rust only so far) | `SCAN.md` q2 | done (#125) | - |
| 11 | Other modules: ports, paths, logging | spec s4 "Other modules" | done: design `docs/MODULES.md` (#63, 0.5.24); ports P1-P4 (#64, 0.5.25), interface v2 + P5 (#66, 0.5.27), logging L1-L3 (#68, 0.5.29), paths T1-T5 (#70, 0.5.31); `synapsed` adopts ports in its own PR (the Synapse lane said yes 2026-10-30) | - |
| 12 | Further customers: lanes' tooling, direct-backend projects through PersistAnt | spec "First customers" | done: `synapsed` uses ports (synapse #400) and AntSpawn is on 0.11.3 (read 2026-12-11, `docs/adoption/`); no patch for lane tooling | - |
| 13 | Export a schema as JSON Schema for editors | `PRIOR-ART.md` (schemars) | done (CireSnave 2026-11-07: "Row 13 is approved."): `Schema::json_schema` and `configurant json-schema <schema>`; secrets left out | - |
| 14 | Env/CLI list items containing a comma | HANDOFF "Known gaps" | done: backslash escape `\,` (PM 2026-10-25), 0.3.0 | - |
| 15 | Module validation for schema defaults | HANDOFF "Known gaps" | done: defaults checked by a registered module at load (PM 2026-10-25), 0.4.0 | - |
| 16 | `ValueDef.min/max` as f64 (ints above 2^53) | HANDOFF "Known gaps" | done: `Bound` (int or float), exact int comparison, 0.5.0 | - |
| 17 | Publish 0.2.26 onward (crates.io has 0.2.25) | PM, 2026-10-24 | done: 0.5.33 published 2026-10-30 (read back on crates.io, tag `v0.5.33`); the PM publishes each later batch | - |
| 18 | Re-check the CodeRipper waiver on every `eframe`/`accesskit` bump | this file | standing | nothing: standing, acts on the next `eframe`/`accesskit` bump |
| 20 | Plain-language prompts: a question, an example and a hint per value, rendered by every front end | PM wave 0 (2026-10-28) | done: prompt and example (0.5.7, #46), hint (0.5.9) | - |
| 21 | Serialisable view-model: `Session` fields, review, plan and an event set (set, unset, next, back, confirm) as serde data, secrets still `<redacted>` | PM wave 0; platform-fit finding (PM 2026-10-28) | done: `configurant::view` (`Driver`, `View`, `Event`, `Reply`), 0.5.10; `next`/`back` events arrive with the step engine, row 26 | - |
| 22 | Library options as a schema fragment (`Schema::parse_with`, mounts) | `docs/SCHEMA-FRAGMENTS.md` | done: `Schema::parse_with` and `Mount` (0.5.11) | - |
| 23 | Projection of settings into a form: sections, order and visibility derived from the schema | PM wave 0 | done: `View::sections`, `file_only`, schema `section` and `advanced` (0.5.12) | - |
| 24 | WebHostAnt options shipped as a fragment | `docs/SCHEMA-FRAGMENTS.md` | done: adopted in WebHostAnt #72 (merged 2026-12-04) | - |
| 25 | SecretAnt connector (`SecretSource` adapter crate); same as row 4 | `SECRET-SOURCES.md` s4 | done: same as row 4 | - |
| 26 | Step engine: ordered steps, conditions, back/next, resume; one engine for TUI, GUI and browser | PM wave 0 | done: L, needs 20, 21, 23 (all done); design in `docs/STEP-ENGINE.md`, two PRs: (a) schema `[[step]]` + ordering done (0.5.14); (b) `Wizard` + events + `View.wizard` + resume done (0.5.15); renderers (TUI, GUI, browser) adopt it in their own rows | - |
| 27 | Hand redaction to RedactAnt and delete our copy (`src/config.rs` `REDACTED` and the substring redaction) | ant-fit finding | done: 0.7.2 (PR pending), redactant 0.1.2 | - |
| 28 | Plan executor with confirmation (dirs, files, commands) for installers | ant-fit finding | done: L, design `docs/PLAN-EXECUTOR.md` (#56, 0.5.17); (a) types, validation, hash, inert `describe` (#58, 0.5.19), (b) run + state + resume (#59, 0.5.20), (c) undo + services (#60, 0.5.21); needs 26 (done) | - |
| 29 | Browser wizard renderer | platform-fit finding (PM 2026-10-28) | done: L, needed 21, 26 and HTTPAnt (published, 0.5.19); design note `docs/BROWSER-WIZARD.md` (loopback, server-rendered pages, new crate `configurant-web`; WebHostAnt does not fit); HTTPAnt 0.5.19 published; slice (a) built (0.5.41): crate, actor, pages, safety rules; (b) JSON endpoint built (0.5.42); (c) example, README and fresh-eyes trial built (0.5.43); test fix (0.5.46); `configurant-web` 0.5.46 published to crates.io by the PM 2026-10-31 (the other five crates at 0.5.43); registry flip waits for one outside use (CireSnave); follow-up: row 32 | - |
| 30 | Easy-gate: README hello-world, examples compiled and run in CI, fresh-eyes trial before a first or breaking release; hub card `easyants-card.toml` | EXPECTATIONS 6.24 (CireSnave 2026-10-28) | done: README, example and CI run (0.5.8); trial of published 0.5.16 passed and the card is `ready` (0.5.18); README drift test added | - |
| 31 | Fragment migrations: a fragment carries its own `[[migration]]` steps and `config_version` under the mount | `docs/SCHEMA-FRAGMENTS.md` item 5 | done (PM 2026-11-10: build ahead in small slices): fragment `config_version` and `[[migration]]`, `Schema::migrate` and `migrate_mount_back` (0.7.3, #102); `configurant migrate --mount NAME=FILE` (0.7.4, #103); the editor writes both markers on a new file, an existing unmarked file is left alone (0.7.5, #104) | - |
| 32 | Browser wizard: no cookie for another port to receive (a session path `/s/<session>/` instead of the `cw` cookie) | `docs/BROWSER-WIZARD.md` "Known limit" (pm-assist read of #80) | done (0.6.0): session path, no cookie; residual (the address in the browser history) written in `docs/BROWSER-WIZARD.md`; publish with the other crates | - |
| 33 | Projection: render resolved non-secret values into a host format (env map, wrangler `[vars]`, compose `environment:`); secrets as source references only | PM task 2026-11-08 (CireSnave, WebHostAnt design D7) | done: `Config::project`, `Projection::render`, `configurant project` (0.7.1) | - |

## Completeness read 2026-12-04 (can a stranger depend on it in production?)

Read at main 004a344: `README.md`, the crate READMEs, `SECURITY.md`, `docs/DESIGN.md`, `docs/SCAN.md`, `ci.yml`, and
the save paths in `src/edit.rs` and `src/main.rs`. Nothing was built. What exists: schema checks, layering, named errors,
redaction with leak tests, `explain`, migrations, five front ends, CI on Linux and Windows with an MSRV job.

| # | Gap | Evidence | State |
|---|---|---|---|
| 34 | Saving a config file is not atomic: a crash or full disk mid-write leaves a truncated file | `save_with_backup` and `migrate --write` call `std::fs::write` on the target | done (this branch) |
| 35 | A user guide: loading a file and the environment, what each error means, CLI exit codes | the README hello-world loads schema defaults only; no error reference | done (this branch): `docs/GUIDE.md`, its program run by `tests/guide_example.rs` |
| 36 | Every public item documented, enforced by `missing_docs` | text count: about 72 of 372 `pub` items have no doc comment (not compiler-checked) | done (this branch): `#![warn(missing_docs)]` in every library crate |
| 37 | Upgrade guide and compatibility promise | breaking changes are only inside `CHANGELOG.md` | done (this branch): `docs/UPGRADING.md` |
| 38 | Threat note: untrusted schema or config file, module trust, `Plan` execution, same-user limit | `SECURITY.md` lists scope only | done (this branch): `docs/THREAT-MODEL.md` |
| 39 | Malformed and hostile input never panics (schema, config file, migrations, env text), with size and depth bounds | no property or fuzz test in any manifest | done (this branch): `tests/known_bad_hostile.rs`, 1 MiB text bound |
| 40 | `#![forbid(unsafe_code)]` in every library crate | no `unsafe` found in the sources, and nothing forbids it | done (this branch) |
| 41 | macOS in CI | the matrix is Linux and Windows | done (this branch): `build-test (macos-latest)` |


## Fresh-eyes trial 2026-12-04 (`docs/FRESH-EYES-TRIAL.md`)

| # | Gap | Evidence | State |
|---|---|---|---|
| 42 | A partial scan says how many calls were unresolved, not where | scan of the lanes' Python tooling: 8 candidates, 7 proposed, 1 unnamed | done (branch `scan-server-defaults`): the report lists each file and line, `tests/known_bad.rs` |
| 43 | `--server` drops the default `--stdio` and the scan times out; the default server name does not find npm's `.cmd` shim on Windows | trial item 10 | done (branch `scan-server-defaults`): `tests/server_command.rs` |
| 44 | A scanned `os.environ["X"]` is not proposed as `required` | trial, smaller observations | done (branch `scan-server-defaults`): `tests/known_bad.rs` |
| 45 | The README's "In your own project" code is not built in CI, so it can go stale | checked by hand only | done (branch `scan-server-defaults`): `tests/own_project/main.rs` |
| 46 | Take `persistant` 0.29 (locked 0.21.3, SUP-015) and fix what its API change breaks | CodeRipper sweep 2026-12-15; keep-newest rule | done: persistant 0.29.6 (breaking for `configurant::persistant` users: 0.13, UPGRADING row), no source change needed | - |
| 47 | Split the GUI and TUI `App` types (39 and 37 members, MOD-005 threshold 30) | CodeRipper sweep 2026-12-15 (Info) | done: transfer and list-screen state grouped into private `Transfer` and `Screen` types in both front ends (30 members down from 39 and 37 to under the threshold); no public API change | - |

Order (PM task 2026-12-04): 34, 40, 10, 12, 24, 8, then 39, 38, 35, 37, 36, 41.

## CodeRipper 0.52.0 sweep 2026-12-16 (whole repository, `--profile extended`, at 41a72c8)

Read whole: 55 of 61 rules clean, 6 with findings; `configurant-gui` alone with `--all-features`, `--features wgpu` and `--features scan`: 12 of 12 clean each.

| # | Finding | State |
|---|---|---|
| 48 | GOV-010: `allow(clippy::permissions_set_readonly_false)` without a reason, `tests/known_bad_atomic_save.rs` | done: `reason = "..."` |
| 49 | SUP-015: seven locked packages behind | done for six (`indoc`, `jobserver`, `rustc-hash`, `zlib-rs`, `zune-core`, `zune-jpeg`). **Upstream:** `generic-array` stays at 0.14.7 because `crypto-common` 0.1.7 requires `=0.14.7`, reached through `configurant-tui` -> `ratatui` -> `ratatui-termwiz` -> `termwiz` 0.23.3 -> `sha2` 0.10.9 -> `digest` 0.10.7. Re-check when `termwiz` moves to `sha2` 0.11 |
| 50 | MOD-005: `src/schema.rs` 1125 code lines (threshold 1035) | done: the self-checks (`check_steps`, `check_def`, `claim_key`, `check_migrations`, `check_key`) moved to `src/schema/check.rs`; no behaviour change |
| 51 | DOC-009: no glossary | done: `GLOSSARY.md` |
| 52 | SUP-005: more than three versions of `hashbrown` (0.14.5, 0.15.5, 0.16.1, 0.17.2) and `windows-sys` (0.52.0, 0.59.0, 0.61.2, 0.101.0) | **Upstream, nothing to change here.** `hashbrown`: `dashmap` (via `lsp-bridge` 0.4.4, `configurant-scan`), `petgraph` 0.8.3, `gpu-allocator` 0.28.0 (`wgpu`), `accesskit_consumer` 0.39.3. `windows-sys`: `glutin` 0.32.3, `rustix` 0.38.44 (via `winit`), and the current ones. Re-check on the next `eframe`, `wgpu`, `winit` bump |
| 53 | WSP-011: branch protection unverifiable with the sweep's token | CodeRipper's finding (token scope), reported to CodeRipper; not ours to fix here |
| 54 | Mutation pass on `configurant-gui`, the next pass: 4 of the 17 survivors killed (quit chord 318, detail pane 639, scanning screen 675, edit focus rule 780); 13 left and named in `docs/MUTATION.md`: 354 (guard behind the disabled Edit button), 600 and 703 (scroll heights), 608 (row highlight), 876 (`Url` hint), and `main.rs` 74, 125, 193, 253 (need a window) | done for the four; the 13 are justified by name (PM mutation-other-6) | done: merged in #154 (0.14.6); the 13 left are not killable without a window or pixel state | - |

`ci.yml` pins CodeRipper's reusable `portfolio.yml` at commit `2cd65692` (tag `v0.52.4`; it was `031706d9`, tag `v0.52.2`, before that `ccde62b9`, tag `v0.52.0`, and the 0.48.1 commit). That workflow sets its own `CODERIPPER_VERSION` (0.52.3 at `2cd65692`), so what the CI job installs is read from its log line `installed: coderipper ...`, not from the pin; only my local sweeps built from `ccde62b9` ran 0.52.0 outside CI.

Rows needing a CireSnave call: none open (8 first looks for a way that needs no person). Rows needing a PM call: none open.

## Front-end parity (CireSnave 2026-11-07; table in `docs/FRONT-ENDS.md`)

| # | Gap | Evidence | State |
|---|---|---|---|
| 55 | The command line cannot set a value and save the file, as the terminal and window programs do | `docs/FRONT-ENDS.md` | open |
| 56 | The terminal and window programs cannot migrate a configuration file (the application's version or one mounted fragment's) | `docs/FRONT-ENDS.md` | open |

## Audit items, 2026-12-28 (pm-ants)

| # | Item | Source | State | Needs |
|---|---|---|---|---|
| 57 | Fresh-eyes trial of the published 0.15.7 root crate | pm-ants audit 2026-12-28 | done: `docs/FRESH-EYES-TRIAL.md`, 2026-12-26 | - |
| 58 | Raise the `secretant` floor (0.3.9 to 0.3.13) | pm-ants audit 2026-12-28 | done: with the other dependency floors | - |
| 59 | Test the same fragment mounted twice (load, migrate, carry back) | pm-ants audit 2026-12-28 | done: `two_mounts_of_one_fragment_each_keep_their_own_marker` | - |
