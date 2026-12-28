# configurant-tui

Terminal front end for [ConfigurAnt](https://github.com/ThinkersJournal/configurant).

Install it with `cargo install configurant-tui`, then:

    configurant-tui <schema.toml> --file <config.toml>

`--file` is required; the file is created when you confirm if it does not exist yet. `q` or Esc quits. A schema that does not parse or a file that cannot be read prints one line and exits with code 2.

A schema is a TOML file. `[project]` needs `name`, `version` and `schema_version` (`summary` is optional). A small one, with a secret that comes only from its environment variable:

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

It needs a real terminal: without one it draws and then waits. Other flags (`--help` lists them): `--require` and `--prefer` (a capability a
PersistAnt backend must have, or should have, most important first; for example `--require kv.ttl`, repeatable; PersistAnt, the `persistant` crate, is the storage layer over Apache OpenDAL that provides those capabilities), `--min-durability`, `--endpoint ID=ANSWER`.

Up/Down select a value, Enter opens an empty `new value>` prompt (Tab fills it with the next choice, Esc cancels), and
Enter stages what you typed; a staged value shows as `old -> new`. `u` unstages, `r` reviews, and `y` in the
review writes the file after saving `<file>.bak` (a file that does not exist yet has nothing to save, so the first
write makes no `.bak`). After a write the screen says "Press any key to leave" and the program then exits.
Nothing is written without that confirmation. A value marked
`secret` cannot be edited here: it comes only from its environment variable and is never drawn. A data-transfer
step in a module's plan is listed as not done; this front end cannot run one.

## Add from scan (optional)

Built with `--features scan`, `configurant-tui <schema> --file <config> --scan <project dir>` adds the key `a`:
it asks rust-analyzer which environment variables the Rust project reads, lists the ones the schema lacks (with
a PARTIAL banner if the server could not resolve every call), and writes the ticked ones into the schema after
a review and a `<schema>.bak`. A secret-looking name is proposed as `secret` with no default. It needs
`rust-analyzer` on the PATH (`--scan-server` names another) and is refused while edits are staged; restart the
tool afterwards to edit the new values.

Licensed under MIT OR Apache-2.0.

## Migrate the file

A file older than the schema's `config_version` (or a mounted fragment's) opens at the migration's review: nothing
is written until you confirm, and declining closes the program. For the other migrations `configurant migrate`
offers (back to an earlier version, one mounted fragment back, or up from a named version for a file with no
`config_version`), use the key `m`; it is refused while edits are staged. A confirmed migration saves `<file>.bak` first,
then the program asks to be started again. Mount a library's fragment with `--mount NAME=FILE`.
