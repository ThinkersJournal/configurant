# configurant-gui

Graphical front end for [ConfigurAnt](https://github.com/ThinkersJournal/configurant), built on egui.

Install it with `cargo install configurant-gui`, then:

    configurant-gui <schema.toml> --file <config.toml>

`--file` is required; the file is created when you confirm if it does not exist yet. Close the window to quit. A schema that does not parse or a file that cannot be read prints one line and exits with code 2.

A schema is a TOML file. A small one, with a secret that comes only from its environment variable:

```toml
[project]
name = "demo"
version = "1"
summary = "demo"
schema_version = 1

[[value]]
key = "server.port"
type = "int"
default = 8080
description = "listen port"

[[value]]
key = "db.password"
type = "string"
secret = true
env = "APP_DB_PASSWORD"
description = "the database password"
```

`type` is one of `string`, `int`, `float`, `bool`, `path`, `enum`, `list`; `env` names the variable the value comes from. The ConfigurAnt
README (the `configurant` crate) shows the rest of the format. An `enum` also needs `choices = ["sqlite", "redb"]` (its `default` must be one of them); a `list` needs no extra field, and its items are separated by commas on the command line and in the environment (`\,` for a comma inside an item).

It opens a window and prints nothing while it is open; `--file` names the file it will write (it need not exist yet).

Click a value (or Tab to it) and press Edit; Enter in the box stages the value, and a bad value stays in the box
with its error. Review and confirm shows every change; "Write the file" saves `<file>.bak` and then the file.
Nothing is written without that confirmation. A value marked `secret` cannot be edited here: it comes only
from its environment variable, and the window never holds or draws it. PersistAnt (the `persistant` crate) is the
storage layer over Apache OpenDAL that provides the capabilities `--require` names. When a change moves a PersistAnt
backend, the window asks for the two endpoints (a path, or `env:NAME` for a URL; a URL is never typed), copies
the data, and writes the file only if the copy read back equal. Flags: `--require` (a capability the backend must have, for example `--require kv.ttl`; repeatable), `--prefer`,
`--min-durability`, `--endpoint ID=ANSWER`. Keyboard-only use is covered by tests, and what NVDA says by a CI job. Labels are covered by
tests; see `docs/GUI.md` in the repository for what is and is not accessible.

Licensed under MIT OR Apache-2.0.

## Migrate the file

A file older than the schema's `config_version` (or a mounted fragment's) opens at the migration's review: nothing
is written until you confirm, and declining closes the program. For the other migrations `configurant migrate`
offers (back to an earlier version, one mounted fragment back, or up from a named version for a file with no
`config_version`), use the "Migrate" button; it is refused while edits are staged. A confirmed migration saves `<file>.bak` first,
then the program asks to be started again. Mount a library's fragment with `--mount NAME=FILE`.
