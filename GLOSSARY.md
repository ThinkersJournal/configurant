<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Glossary

The words this project uses, each with where to read more. Names in `code` are the library's own items.

- **Schema**: the plain TOML file (`configurant.toml`) that declares every value, its type, default and rules. No code is generated from it. (`docs/DESIGN.md`)
- **Value**: one setting a schema declares, addressed by a dotted key such as `server.port`. May be marked `secret`.
- **Secret**: a value that never reaches an error, `Debug`, `Display`, `explain`, `help`, a file or a command line. It comes from the environment or from a named `source`. (`docs/SECRET-SOURCES.md`)
- **Table / map**: a schema entry for repeated rows (table) or free keys (map). Both are file-only: no environment variable or flag sets them.
- **Layer**: one input to a load. The order is default, then file, then environment, then command line; a later layer wins. `explain` shows every layer and which one was used.
- **`Loader`**: collects the inputs of one load (file text, an environment map, an argument list) and builds a `Config`. It reads none of them itself.
- **`Config`**: a validated configuration with the history of every value.
- **Origin**: where a value, or an offending input, came from (a layer, with its name).
- **Fragment**: a library's options shipped as schema text. **Mount**: the application's choice to include a fragment under a name; two mounts of one fragment under two names stay separate. (`docs/SCHEMA-FRAGMENTS.md`)
- **Migration**: a step that carries a file from one `config_version` to the next, or back. A fragment carries its own.
- **Step / wizard**: an ordered group of values, possibly conditional, that a front end walks through; the `Wizard` holds where the person is and what they can do next. (`docs/STEP-ENGINE.md`)
- **Front end**: a program that shows the schema to a person: the command line, `configurant-tui`, `configurant-gui` and the browser wizard in `configurant-web`.
- **`Session`**: staged changes to a loaded configuration. **`Confirmed`**: the changes a person has confirmed; the only source of new file text and of a plan to execute.
- **Module**: the plug-in interface through which a schema value is given meaning (validation, choices, a plan on change). Modules are registered in `Modules`. The PersistAnt module is behind the `persistant` feature. (`docs/MODULES.md`)
- **Provider**: the module named in a value's `provider` field, which judges that value.
- **`Needs`**: what the project needs from the choices a module offers, as capability strings and an order; the module defines their meaning.
- **`Plan` / `Action`**: what should happen after a value changes, as data. Only a front end executes a plan, and only after confirmation. (`docs/PLAN-EXECUTOR.md`)
- **Data transfer**: the action that copies stored records from one backend to another when a storage backend value changes. A front end runs at most one per plan. (`docs/TRANSFER.md`)
- **Projection**: the resolved non-secret values rendered into a host's format (environment map, wrangler `[vars]`, compose `environment:`); a secret appears only as a source reference. (`configurant project`)
- **Scan**: `configurant-scan` reads source code and proposes schema entries; a proposal is a suggestion, never written without acceptance. (`docs/SCAN.md`)
- **Known-bad test**: a test written first for a new rule, shown to fail when the code under it is mutated. (`tests/known_bad*.rs`)
