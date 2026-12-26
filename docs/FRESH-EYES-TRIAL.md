<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Fresh-eyes README trial

- **Date:** 2026-12-04.
- **Who:** a new subagent, model pinned to Sonnet, with no earlier work on this repository. **Limit:** it ran under the
  same agent harness on the same machine, which can load this project's agent instructions (a few lines saying what
  ConfigurAnt is) into a subagent. It was told to read nothing under the projects folder, the repository, its web
  pages, docs.rs or the library source, and reports that it did not; that was not independently checked.
- **Given:** `README.md` at 69247c4 (0.8.14), a two-variable Rust program and a five-setting Python program, both
  written for the trial. Crates came from crates.io.
- **Substitutions:** listed in the report. Local paths are redacted as `<trial>`; nothing else is changed.

## After the trial

Documentation text only (the README, the crate description and crate-level doc comment, and the one comment in
`examples/quickstart.rs`, which must match the README):

- Report 1, 2: the layering comment was wrong. Fixed; new section "In your own project" shows `.env`, `.cli`, `.file`.
- Report 3 to 7: the new section shows a schema file, the types, the flag form, the file form and `explain`.
- Report 8, 9, 10: the README now says the examples are not in the crate, that the scanner is a separate install,
  and how to run it. It also says a proposal is not marked `required`.

The new section's schema, file and loader code were built and run from the README's own text against this branch.
A second stranger read it on 2026-12-07 (below). Code gaps are ROADMAP rows 42 to 45.

## The report, as returned

**ConfigurAnt fresh-user test: all four tasks succeeded, but tasks 2 and 3 needed guesses the README does not cover.**

**Results**
1. **Quickstart: works as written.** `cargo add configurant`, pasted the snippet, `cargo run`: exit 0, no program output, as described. The only addition was `[workspace]` in the new project's Cargo.toml, to isolate it.
2. **rustapp: succeeded.**
   - Observed: default 8000; `app.toml` gave 8100; `APP_PORT` gave 8200; `--port 8300` and `--port=8301` won over both.
   - `explain` listed every layer, marked the winner `<- used`, and showed the token as `<redacted>`.
   - The program never printed the token, including when it was passed as `--api-token <value>` or placed in the file; both were rejected. The one match in my log was my own echo of that command line.
   - Bad int, misspelled flag and misspelled file key gave clear errors, with a suggestion for the misspellings.
3. **pyapp: succeeded.** `configurant-scan` proposed APP_HOST, APP_PORT, APP_DEBUG and DB_PASSWORD (marked secret). After `--accept ... --write`, `check`, `describe`, `explain`, `project` and `json-schema` all worked.
4. **CLI: succeeded with my own schemas.** `check`, `describe`, `migrate` (including `--write`), `json-schema`, `project` (env, wrangler, compose, `--from-env`), `explain`, `keys` (clean and unknown-key cases) and the `deserialize` snippet all worked. `migrate` was only a 1 -> 1 no-op, so a real migration is untested.

**README problems (most serious first)**
1. **"`let c = Loader::new(&schema).build().unwrap(); // default < file < env < command line`"** and "a `--flag`, an environment variable or a config file would change it" are wrong or badly misleading. With exactly that code, `APP_PORT=9001` and `--port 9002` both still printed 8000. Each layer must be added explicitly: `.file(name, text)`, `.env(BTreeMap<String,String>)`, `.cli(Vec<String>)`.
2. **Those three methods are not in the README at all.** I found them from compiler errors. `.file()` takes the text, not a path, so the app reads the file and handles "not found" itself. `.cli()` worked with argv minus the program name (`skip(1)`); I had to guess that. `flags`, `command_line`, `argv`, `cli_args` and `arguments` do not exist. The compiler errors showed me the signature lines from the crate source; I did not open any source file.
3. **No standalone schema file example.** The only example is the inline `value = [{...}]`. The location of the file, the use of `include_str!`, and the `[[value]]` form (learned from scan output) were guesses.
4. **The `type` choices are not listed.** I got them from an error: string, int, float, bool, path, enum, list, table, map.
5. **The `flag` format is not stated.** `flag = "port"` gave ``configurant: rustapp/configurant.toml: flag `port` must look like `--name` ``. It is also not stated whether a value without `flag` gets one automatically; `describe` shows `(no flag)`.
6. **The config file format is never shown** (file name, `[server]` / `port = ...` nesting, `config_version`). I guessed nested TOML and it worked.
7. **`explain` in an application is not shown.** I guessed `c.explain(key) -> Result<Explanation, _>` and that it prints with `{}`. I wrote my own `explain` subcommand and stripped it from argv before `.cli()`.
8. **"`configurant check examples/configurant.toml`"** fails for a crates.io user: `cannot read examples/configurant.toml: The system cannot find the path specified. (os error 3)`. The examples exist only in the repository. The `DEMO_PORT=9000 ... server.port -- --port 9100` line depends on that unseen file too.
9. **`cargo install configurant` does not install the scanner.** "the other crates are ... `configurant-scan`" does not say it needs its own `cargo install`.
10. **`configurant-scan` has no usage instructions**; the README only says it "proposes values".
    - It requires an existing schema (`cannot read pyapp/configurant.toml ... (os error 2)`). I guessed a minimal one containing only the `project` line.
    - It requires a language server that the README never mentions: ``language server `pyright-langserver`: ... Failed to spawn process: program not found``.
    - On Windows the default name still was not found with the npm `.cmd` shim's folder on PATH.
    - `--server <full path to pyright-langserver.cmd>` alone gave `LSP error: Request timed out after 120000ms`. It worked only after adding `--server-arg=--stdio`. Neither the README nor `--help` says this.

**Smaller observations**
- `DB_PASSWORD` is mandatory in Python (`os.environ[...]`), but the scanned schema has no `required = true`, and `check`, `explain` and `project` ran without complaint about it.
- Scanned descriptions are placeholders ("read from the environment as ..."), and no flags are proposed.
- The README does not explain `required`, `source` or `provider` and other fields it lists, or how secret values are typed (I used `type = "string"` and `c.get::<String>`).
- "(secrets are enforced) never read from a file or a flag" held in my tests.

**Substitutions**
- My `rustapp/configurant.toml` and `pyapp/configurant.toml` in place of `examples/configurant.toml`.
- `rustapp/app.toml` as the config file.
- `APP_PORT` in place of `DEMO_PORT`.
- Pyright installed locally with npm into `pyls/` (an npm package, not a crate, needed by the scanner).
- Fake token values only.

**Not tried:** `configurant-tui`, `configurant-gui`, `configurant-secrets` / `source`, the `persistant` feature, `keycheck` from `build.rs`, and the linked docs (off limits).

**Versions**
- `configurant` library: 0.8.13 in `quick`, 0.8.14 in `rustapp` (resolution changed during the session).
- `configurant` and `configurant-scan` binaries: 0.8.13.
- serde 1.0.229, pyright 1.1.414, cargo and rustc 1.100.1, Python 3.15.2.
- Installing both binaries warned that `pin-project-lite 0.2.17` in their Cargo.lock is yanked.

**Environment:** plain cargo linked fine, so `cg.ps1` was not used (I only printed it). `CARGO_TARGET_DIR` and `--root` stayed inside `<trial>`, with `CARGO_BUILD_JOBS=2`. Cargo's usual shared registry cache was used. Nothing under the projects folder was read.

## Second trial, 2026-12-07 (0.10.1)

A new Sonnet subagent with the README at 00b2621 and crates.io 0.10.1 only; same harness limit as above (not independently checked that it read nothing else). Quickstart, own-project program, layering, `explain`, secret redaction, `check`, `describe`, `migrate`, `json-schema` and `project` worked as written; the scanner stopped at the missing `pyright-langserver`, as the README says. Every complaint of the first trial was answered. New spots (snippet needs the `use` line and a `Result` main, stale Status 0.8.x and 0.8.14 wording, `project --format` values) are fixed in prose. Open, unverified: whether CLI `explain` can take a config file; the scan flow was not run end to end.

## Third trial, 2026-12-15 (README at ba37abc, crates.io 0.11.6)

A new Sonnet subagent with only the README at origin/main ba37abc; same harness limit as above. **Limit:** 0.12.0 is not published, so it ran against 0.11.6; 0.12.0's change is the GUI's `eframe` bump, which no hello path touches, so this does not show 0.12.0 itself. Quickstart, own-project program (default < file < env < command line, checked one layer at a time), library `explain`, secret redaction (`Debug` and CLI `explain`), `check`, `describe` and CLI `explain` worked as written; named errors with suggestions held. Skipped: scanner, `migrate`, `json-schema`, `project`, `keys`, `deserialize`. Open spots: the README's CLI `explain` line depends on `examples/configurant.toml`, which crates.io users lack; how CLI `explain` takes a config file is not stated; the in-project snippet still needs the reader to add `use` and `main`. Not tried: a secret placed in a file or passed as a flag.

## Fourth trial, 2026-12-16 (README at 0.14.0, path dependency)

- **Who:** a new Sonnet subagent given only `README.md` of 0.14.0; the crate was a path dependency on a `git archive` of
  `origin/main` (0.14.0 is not on crates.io yet). Limit: same harness as above; it reported reading nothing else.
- **Result:** the quickstart, a four-setting program (int, string, bool, secret; layering default < file < env < CLI) and the
  subcommands `check`, `describe`, `keys`, `json-schema`, `project` (env, wrangler, compose), `explain` and `migrate` all worked
  as written. The secret was never printed (`explain`, `Debug`, errors, the file, a flag).
- **Fixed in the README:** the comment about `read_to_string(..).ok()` named code the example does not use; the commands
  did not say the schema file comes first, nor what `migrate` prints for a schema with no `[[migration]]` steps (the file,
  unchanged).
- **Left as is:** modules, `[[table]]`/`[[map]]`, the plan and transfer, and the GUI/TUI are reference material the README
  names and the guide and `docs/` explain; a README-only reader cannot follow them. Repeat against the registry after the
  PM publishes 0.14.

## Fifth trial, 2026-12-17 (README at 0.14.1, crates.io 0.14.1)

- **Who:** a new Sonnet subagent given only `README.md` of 0.14.1; it used `cargo add configurant@0.14.1` and
  `cargo install configurant@0.14.1`. Same harness limit as above.
- **Result:** the quickstart, the "In your own project" program (layering default < file < env < CLI), the secret never
  printed (`explain`, `Debug`, errors, the file, a flag) and `check`, `describe`, `migrate`, `json-schema`, `project`
  (env, wrangler, compose), `explain` and `keys` all worked as written.
- **Fixed in the README:** how a bool flag is written (`--verbose` alone, or `--verbose=false`; `--verbose true` is an
  unexpected argument); that `keys` takes the schema and then the source directory.
- **Left as is:** the error output is Rust's `Debug` form and each variant is explained in the guide; `--to` of `migrate` is in
  `--help`; modules, the plan and transfer, and the GUI and TUI are reference material the README names.

## Sixth trial, 2026-12-19 (README at 0.14.8, crates.io 0.14.8)

- **Who:** a new Sonnet subagent given only `README.md` of 0.14.8 (the file at tag `v0.14.8`); it used `cargo add configurant@0.14.8` and
  `cargo install configurant@0.14.8`, a registry dependency only. Same harness limit as above. Read before it ran: crates.io
  `max_version` 0.14.8, the tag `v0.14.8` on `origin` (the commit `origin/main` was at), docs.rs `doc_status` true for 0.14.8.
- **Result:** the quickstart, the "In your own project" program (default 8000, file 9000, environment 9500, `--port 9100` and
  `--port=9100` winning), `explain`, `check`, `describe`, `migrate` (with and without `--write`), `json-schema`, `project` (env, wrangler,
  compose) and `keys` (a typo caught, with a suggestion) all worked as written. A secret set in the environment, a file or a flag was
  never printed (`explain`, `Debug`, errors, the project outputs, the files).
- **Fixed in the README:** it did not say that `explain` without `--file` has no file layer in its answer.
- **Left as is:** the fields of a value (`source`, `provider`, `privileged`, `restart`) are listed, and the guide explains the ones a
  newcomer meets; an unknown flag to `explain` exits 2 with a message (the agent read no exit code; checked: 2, and a suggestion
  where a near key exists, none for a secret key); a wrong-typed value of a non-secret key is echoed in the error by design.

## Member crates, 2026-12-19 (READMEs at 0.14.8, crates.io 0.14.8)

The six trials above were of the `configurant` crate. Until now none of the member crates' own READMEs had one (pm-ants, 2026-12-19).
Six new Sonnet subagents, one per member, each given only that crate's `README.md` (the file at tag `v0.14.8`) and crates.io 0.14.8; none was
told anything else, and each was told not to read the repository or the web. Same harness limit as above (not independently checked that none
read more). A secret canary (`hunter2-canary`) was put where each could read it and every output was searched for it.

| Crate | Verdict | Secret in the output | What it could not do |
|---|---|---|---|
| `configurant-gui` | no | no (weak: could not see the window) | drive the window; about 8 tries to learn the schema format |
| `configurant-tui` | no | no | drive the keys (no pty), so edit, review and write paths were not tried |
| `configurant-scan` | no | no | run Python and TypeScript (servers not installed) |
| `configurant-secrets` | **yes** (the example compiled and ran; `file:db_password` reached the program, a missing file was `NotFound`, an empty one `Empty`; no secret appeared in any output; the Unix permission check was not tried, the machine being Windows) | did not name `config.value` and its `ConfigValue`; did not say that a name with a path in it is refused by `resolve` as `BadReference`, or that the errors implement `Display` |
| `configurant-secretant` | no | no | none |
| `configurant-web` | yes, with effort | no | none |

- **Fixed in the READMEs (this PR):** every one lacked what a stranger needs first. `gui`, `tui` and `scan` gave no schema format, so each
  agent worked it out from error messages; they now show a small schema with a secret and the variable it comes from. `tui` did not say it needs
  a real terminal (without one it draws and waits) or list `--require`, `--prefer`, `--min-durability` and `--endpoint`. `scan` did not say a
  Rust scan needs a `Cargo.toml` (without one the run is slow and partial), that each language's server must be installed, that `--accept` alone
  prints and changes nothing, or that `--write` refuses an existing `.bak`. `secrets` had a four-line snippet that is not a program; it is now a
  complete one and compile-checked. `secretant` named no `secretant` version, so `cargo add secretant` gave a second, different version and a
  type mismatch with the adapter's; it now says to use the one the adapter brings, and how a store is made. `web` did not say how a secret is
  declared, its sample had no `.env(...)` to feed one, and it did not say the program ends after the confirmation.
- **In the code:** `Config::value` now returns a `ConfigValue` that shows `<redacted>` under `Debug` (see the changelog).
- **The `secretant` pin:** the published adapter 0.14.8 depends on `secretant` 0.2.28, while `cargo add secretant` gave 0.3.0; the adapter on
  `main` moved to 0.3.0 in 0.14.13, which needs the publish. Fixed in 0.14.13, needs publish.
- **Left as is:** `ReadUnlock::Os` is the only unlock the `secretant` README shows (the others are in that crate's docs); the form field names and
  action values of the `web` pages are documented by the JSON API, not the HTML; the `gui` build failed on the agent's machine until
  `RUSTC_WRAPPER` was emptied (its own `sccache`, not ours).
- **Not tried:** the GUI window and the TUI keys, so a secret's path through editing, review and writing in those two was not exercised by a
  stranger (the repository's own tests cover them); the Python and TypeScript scans; a repeat against the registry after 0.14.13 is published.


## Re-trial of the member crates and the root, 2026-12-19 (README at 0.15.0, crates.io 0.15.0)

Seven fresh agents (the root and the six members), each given only the README at the `v0.15.0` tag and the registry crates at 0.15.0. Every
build went through the shared build queue (`tools/build-slot.py`), which held every one of them for 65 to 100 minutes without a slot, so a trial
that had not compiled by then is recorded as **not completed**, not as a verdict. docs.rs built 0.15.0 for all seven crates (`doc_status`
true, read 2026-12-19 17:07Z), including `configurant-gui` and `configurant-tui`, which had no docs.rs build at 0.14.8.

| Crate | State at the time of writing | Gaps found by reading the README against the 0.15.0 source |
|---|---|---|
| `configurant` (root) | **yes** (a second agent, once the queue had room: installed, ran the four-setting program with layering default < file < environment < command line, `explain`, `check`, `describe`, `migrate`, `json-schema`, `project` in three formats and `keys`; everything behaved as written; no secret appeared in any output or file) | did not say what `config.value(key)` returns; the `explain` example's `DEMO_PORT` is the example schema's own variable, and the page did not say so |
| `configurant-secrets` | **yes** (the example compiled and ran; `file:db_password` reached the program, a missing file was `NotFound`, an empty one `Empty`; no secret appeared in any output; the Unix permission check was not tried, the machine being Windows) | did not name `config.value` and its `ConfigValue`; did not say that a name with a path in it is refused by `resolve` as `BadReference`, or that the errors implement `Display` |
| `configurant-web` | **yes, mostly** (a second agent after a 14-minute slot wait: built, started on 127.0.0.1, the launch address redirected to a session path, a `set` event changed the port, two `next` events reached the review, `confirm` wrote the file and the program ended; the secret showed as `<redacted>` with no input box; no secret appeared in any response or file, with no positive control for that search) | schema format referred to without a link; the event names and that `next` is sent once per step; that a `curl` POST needs an `Origin` header; that the written file gets a `config_version` line |
| `configurant-gui` | **yes, with gaps** (installed, the sample schema loaded, the window opened and printed nothing, a bad schema and a missing file each gave one clear line and exit 2; no secret appeared in anything it printed or in any file; the window was not clicked, so edit, confirm and write were not tried) | gave no install command, did not say `--file` is required, how to close the window, or the exit code |
| `configurant-scan` | **yes** (installed, ran, accepted, wrote; about 40 minutes of the install were queue time); no secret appeared in any output or written file; the Python and TypeScript scans were not run | did not say which default forms are found, so a named-constant or `unwrap_or_default()` default silently gave none, and a `string` type for a port |
| `configurant-tui` | **yes, with caveats** (installed after a long queue wait; drew `server.port 8080` and `db.password <redacted>`; no secret appeared in any output or file it made; no tty, so no keys, review or write) | did not say `--file` is required, how to quit, or which `[project]` fields are required (the error named the field, not its table) |
| `configurant-secretant` | **no** (one `secretant` in the lockfile, the schema line worked, a missing name failed as described; no secret appeared in any output; but the snippet needs the OS keyring, so it could not run on a plain machine, and a store, the read-back and the `.build()` step were found in other crates) | no way to make a store or unlock without the keyring, no read-back, a snippet that stopped before `.build()` |

- **Fixed in the READMEs (this PR):** root: one line showing `config.value("api.token")` and what it returns, and a note that the `explain`
  example uses the example schema's variable and key. `secrets`: `config.get` returns a plain `String`, `config.value` returns a `ConfigValue` that shows
  `<redacted>` under `Debug` and `Display`; `SourceFailure` and `ResolveErrors` implement `Display`; `resolve` refuses a name that is not bare as
  `BadReference`, a missing file is `NotFound` and text that is too large or not UTF-8 is `Invalid`. `gui`: the install command, that `--file` is required, how to quit and the exit code. `secretant`: a compile-checked example that makes a store with a passphrase, resolves, builds and reads the value back. `tui`: the install command, that `--file` is required, how to quit, and the required `[project]` fields. `scan`: which default forms are found and that the type follows the literal. `web`: the schema format in one sentence with a link, how
  `curl -si` on the launch address shows the session path, the six events, that `next` is sent once per step, the `Origin` header a `curl` POST needs and the `config_version` line.
- **Against the earlier trial:** the earlier trial said no for `gui`, `tui`, `scan`, `secrets` and `secretant` and yes with effort for `web`; this one says yes for the root,
  `scan`, `secrets` and `web`, yes with caveats for `tui`, yes with gaps for `gui`, and no for `secretant`, whose README now has an example that runs without the OS keyring.
- **Not tried:** the window and keys of `gui` and `tui`; the Python and TypeScript scans.
- **Two more gaps closed after the re-trial:** the `gui` and `tui` READMEs now say what an `enum` (`choices`) and a `list` (no extra field; comma-separated, `\,` inside an item) need, and show `--require kv.ttl`. `PersistAnt` is still named without a definition in those two READMEs.

### Re-trial of the terminal program in a real terminal, 2026-12-20 (README at v0.15.0, `configurant-tui` 0.15.0 from crates.io)

A fresh reader ran the installed program inside tmux (WSL Ubuntu-24.04), working from the v0.15.0 README alone, and drove every key by name: Up and Down
(the selection moved), Enter (a `new value>` prompt), a typed value (shown as `old -> new`), Tab (a choice filled the prompt), `u` (the staged change
reverted), `r` (the review listed the change), `y` (the change was written; a second write over an existing file left a `.bak` holding the earlier text),
`q` (the program exited), and Enter on the secret (refused with a message). The secret value appeared in no capture and no file (a positive control
found the word in a file made on purpose). Verdict: yes, the example and the key line were enough to start and edit a number. The gaps it named, now
in the README: Tab fills the prompt and Esc cancels it, a staged value shows as `old -> new`, the first write of a new file makes no `.bak`, and the
screen waits for a key after a write.

## Registry trial of the root crate, 2026-12-26 (README at `v0.15.7`, crates.io 0.15.7)

One fresh agent (Sonnet), given only the README at the `v0.15.7` tag, installed `configurant@0.15.7 --locked` from crates.io and added `configurant = "=0.15.7"` to a new crate
(`configurant --version` printed `configurant 0.15.7`; rustc and cargo 1.100.1; `serde` 1.0.230 in both lock files). Every build went through the build queue (the install waited about 25 minutes for a slot, the other builds 6 to 7 minutes).

| Step | What it ran | What it printed |
|---|---|---|
| Quickstart | `cargo add`, the snippet in `src/main.rs`, `cargo run --locked` | nothing, exit 0 |
| Own project | the README's two-value schema, `app.toml` with `[server] port = 9000` | port 8000 (default), 9000 (file), 9500 (`APP_PORT`), 9100 (`--port`); `explain` lists the four layers with `<- used` on the command line; `get` of the unset secret is an error; `{:?}` and `{}` of the secret's `ConfigValue` print `<redacted>` |
| Bool flag | `--verbose`, `--verbose=false`, `--verbose false` | `true`, `false`; `--verbose false` is `UnexpectedArgument { index: 1 }` (exit 1 in the program, exit 2 from the CLI) |
| Reference | `check`, `describe`, `migrate` (and `--write`), `json-schema`, `project` in `env`, `wrangler` and `compose`, `project --from-env` and `--file`, `explain` with `DEMO_PORT=9000 ... -- --port 9100`, `keys` | each command ran as written against the reader's own schema (the examples do not ship with `cargo install`); `keys` printed `unknown key server.prot (did you mean server.port?)`, exit 1 |
| Secret search | `grep` for the fake token over every output and file, `tgt` and `inst` included | 0 hits; the same search finds a planted marker; a token passed on a flag was not echoed in the error |

Gaps found by reading the README while running it: `config.value("api.token")` returns an `Option<ConfigValue>` and the page called it a `ConfigValue`, so printing it directly did not compile; `keys` needs the source directory to exist and the page did not say so. Both are fixed in the README and pinned by `config_value_is_an_option_and_the_readme_says_so` and `keys_with_a_source_directory_that_does_not_exist_exits_2` in `tests/known_bad_readme_claims.rs` (each failed on the old text first). Not tried: `deserialize()`, `configurant-scan`, `configurant-tui` and `configurant-gui`.

### Round 2, 2026-12-26: the typed view, the scans, the terminal and window programs (README at the fixed branch, crates 0.15.7 from crates.io)

One fresh agent (Sonnet) installed `configurant-scan`, `configurant-tui` and `configurant-gui` at `0.15.7 --locked` (each printed `0.15.7`), and built a program on `configurant = "=0.15.7"`; the installs waited 210 to 341 seconds for a build slot.

**Covered:** `config.deserialize()` into the reader's own structs with the environment and command-line layers (the command line won; with `API_TOKEN` unset the error was `Deserialize { reason: "missing field `api`" }`); the Rust scan (3 candidates, `--accept`, `--write`, the `.bak`, and the refusal while the `.bak` exists), the Python scan (pyright installed locally), the TypeScript 5 scan and the TypeScript 7 scan on `node_modules/@typescript/typescript-win32-x64/lib/tsc.exe` (the same two proposals each); the terminal and window programs' refusals (no `--file`, a missing schema, a schema that does not parse, a directory as `--file`, an unknown flag: one line, exit 2); the terminal program drawing `server.port 8080` and `db.password <redacted>` and then waiting without a terminal; a search of every output and file for the fake token (0 hits outside the reader's own struct output, which the search found as its positive control).

**Not completed:** any key driven in the terminal program and any click in the window program (so edit, stage, review, write and `.bak` were not tried there), the terminal program's `--features scan` path, a scan exit code 2 (partial), the `.cmd` shim lookup beyond what was found on `PATH`, and the `configurant` subcommands (round 1).

Gaps and where they went: the typed view's README now says the secret arrives in the struct as plain text and that an unset key is a `Deserialize` error naming the missing field (`deserialize_hands_a_secret_to_your_struct_and_an_unset_key_is_a_missing_field`); the terminal program's README now says a schema that does not parse or a file that cannot be read is one line and exit 2 (`a_schema_that_does_not_parse_or_a_file_that_cannot_be_read_is_one_line_and_exit_2`). Each test failed on the README text first and passes after it. The scan README already names `node_modules/@typescript/typescript-<os>-<arch>`.
