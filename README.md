# ConfigurAnt

```rust
use configurant::{Loader, Schema};
fn main() {
    let toml = r#"
project = { name = "app", version = "1", summary = "demo", schema_version = 1 }
value = [{ key = "server.port", type = "int", default = 8080, description = "port" }]
"#;
    let schema = Schema::parse(toml).unwrap();
    let c = Loader::new(&schema).build().unwrap(); // no file, env or arguments handed in: defaults only
    assert_eq!(c.get::<i64>("server.port").unwrap(), 8080);
}
```

Install with `cargo add configurant`, paste it into `src/main.rs` and `cargo run`. It prints nothing: it succeeds when the
assertion holds. **The library reads nothing by itself**: the value is `8080` because only the schema's default was given
to it. A flag, an environment variable or a file changes it only when you hand that layer to the `Loader` (below). The
`persistant` features are optional and off by default. The schema is the inline TOML above (one value, `server.port`, default `8080`); a schema file of your own is in the next section. This snippet is `examples/quickstart.rs`; CI runs it: the `cargo test` step of the `build-test` job calls its `main` from `tests/quickstart_example.rs`, so it cannot go stale.

## In your own project

Put the schema in `configurant.toml` beside `Cargo.toml`:

```toml
[project]
name = "app"
version = "1.0.0"
summary = "demo"
schema_version = 1

[[value]]
key = "server.port"
type = "int"            # string, int, float, bool, path, enum (with `choices`) or list; tables and maps use [[table]] / [[map]]
default = 8000
env = "APP_PORT"
flag = "--port"         # written with the dashes; a value without `flag` has no command-line flag
description = "listen port"

[[value]]
key = "api.token"
type = "string"
secret = true           # environment (or `source`) only: no default, file or flag
env = "API_TOKEN"
description = "API token"
```

Hand each layer to the loader (**default < file < environment < command line**; add `use std::collections::BTreeMap;` and `use configurant::{Loader, Schema};`; the `?` needs a `main` that returns `Result<(), Box<dyn std::error::Error>>`):

```rust
let schema = Schema::parse(include_str!("../configurant.toml"))?;
let environment: BTreeMap<String, String> = std::env::vars_os()
    .filter_map(|(k, v)| Some((k.into_string().ok()?, v.into_string().ok()?)))
    .collect();
let mut loader = Loader::new(&schema)
    .env(environment)
    .cli(std::env::args().skip(1).collect()); // without the program name; only the schema's flags
if let Ok(text) = std::fs::read_to_string("app.toml") {
    loader = loader.file("app.toml", &text); // the file's text, not its path
}
let config = loader.build()?;
let port: i64 = config.get("server.port")?;
let token: String = config.get("api.token")?; // an error if API_TOKEN is not set
let shown = config.value("api.token"); // an `Option<ConfigValue>` (`None` when no layer set the key): `Debug` and `Display` show `<redacted>` for a secret; `.expose()` gives the `Value`
println!("{}", config.explain("server.port")?); // every layer, and which one won
```

The configuration file `app.toml` nests by the dots in the key:

```toml
[server]
port = 9000
```

A bool flag stands alone (`--verbose`) or takes `=` (`--verbose=false`); `--verbose false` is an unexpected argument.

A complete program, with each error explained, is in the [user guide](https://github.com/ThinkersJournal/configurant/blob/main/docs/GUIDE.md).
(The `if let Ok(..)` above ignores an unreadable file; the guide's program reports it.)

## Propose a schema from existing code

`cargo install configurant-scan` (a separate install). Start with a `configurant.toml` holding only the `[project]`
table, install the language server (`rust-analyzer`; `pyright-langserver` for Python; `typescript-language-server`,
with `@types/node` and TypeScript 5 (`npm install typescript@5`) in the project, for TypeScript; TypeScript 7 scans on its own server, see the `configurant-scan` README), then:

```
configurant-scan configurant.toml --root . --lang python                      # prints proposals
configurant-scan configurant.toml --root . --lang python --accept APP_PORT --write
```

`--server <path>` to the default server keeps its `--stdio`, and on Windows npm's `.cmd` shim is found on `PATH`. A Python `os.environ["X"]` read with no default anywhere is proposed as `required`; other proposals are not marked, so check that yourself. Versions 0.8.14 and earlier need `--server-arg=--stdio` and the shim's full path in `--server`.

## Reference

Each value in the schema takes: `key`, `type`, `default`, `min`, `max`, `choices`, `description`, `prompt`, `hint`, `example`, `section`, `advanced`, `secret`, `env`, `source`, `flag`, `restart`, `provider`, `privileged`, `required`. An unknown field is an error that lists these.

Schema-first configuration for Rust projects. Declare every value once in `configurant.toml`; the
library takes the schema defaults and whatever file text, environment map and argument list your code hands to the
`Loader` (it reads none of them itself), applies them in the order **default < file < environment < command line**,
validates with named errors, and
`explain`s where each value came from. **No generated code**: the schema is a plain file that tools
and humans can edit, and the application reads values through the library. **Secrets are enforced**:
never printed, never read from a file or a flag; they come from the environment, or from a named `source` that `configurant-secrets` fetches (the environment still wins).

The commands below need the binary: `cargo install configurant`. The `examples/` files they name ship in the crate and the [repository](https://github.com/ThinkersJournal/configurant), but `cargo install` leaves no copy to point at: clone the repository or use your own schema. `configurant-tui`, `configurant-gui` and `configurant-scan` are separate installs. ConfigurAnt needs Rust 1.95 or newer (edition 2024).

In every command the schema file comes first; a config file or a key follows, then flags. After `--` come your program's own arguments.

```
configurant check   examples/configurant.toml
configurant describe examples/configurant.toml
configurant set examples/configurant.toml app.toml server.port=9100   # KEY=VALUE pairs, checked as `configurant-tui` checks them; prints the new text, --write saves app.toml.bak first; a secret is refused; the example declares a required secret, so set DEMO_DB_PASSWORD
configurant migrate examples/configurant.toml app.toml --from 1   # schema first, then the config file; prints it (unchanged when the schema has no `[[migration]]` steps); --from is the version of a file with no `config_version` line; --write saves app.toml.bak first
configurant json-schema examples/configurant.toml > configurant.schema.json   # for editors (taplo, Even Better TOML); secrets left out
configurant project examples/configurant.toml --format wrangler   # a host's settings block (`--format env`, `wrangler` or `compose`); secrets named, never printed; reads schema defaults and `--file app.toml`, plus the process environment with `--from-env`
# the environment variable and key below are the example schema's own (`env = "DEMO_PORT"` on `server.port`); with your schema use your own
DEMO_PORT=9000 configurant explain examples/configurant.toml server.port -- --port 9100   # reads this process's environment; `--file app.toml` layers a file (without it there is no file layer in the answer)
```

```rust
// Opt-in typed view: `server.port` is field `port` of field `server`. Nothing is generated.
let settings: Settings = config.deserialize()?; // Settings: your own #[derive(Deserialize)] struct
```

With `deserialize`, the secret arrives in your struct as plain text; an unset key is a `Deserialize` error naming the missing field (a field that can be unset is an `Option` or has `#[serde(default)]`).

Key check (`configurant keys examples/configurant.toml src`: the schema, then the source directory, which must exist; or `configurant::keycheck` from a `build.rs`): finds
Rust code that asks for a key the schema does not define. Known limits: it matches source text, so it sees only
`.get::<T>("k")`, `.value("k")`, `.rows("k")` and `.explain("k")` with a plain string literal; a key read through a
helper function (`fn setting(c: &Config, k: &str) { c.get::<u16>(k) }`, called as `setting(c, "server.prot")`) is
a computed name at the call inside the helper, so it is counted and not checked, and its callers are not followed;
a key built with `format!` or held in a variable is the same; another type's method named `value`, `rows` or
`explain` with a string argument is reported as if it were ours.

Status: pre-1.0 (a breaking change moves the second number). Schema, layering, validation, `explain`, serde struct binding, config-file migrations and the module
interface exist, and the PersistAnt module is behind the `persistant` feature; `configurant-tui` and `configurant-gui` edit a file with review and backup, `configurant-scan` proposes values. Design:
[docs/DESIGN.md](https://github.com/ThinkersJournal/configurant/blob/main/docs/DESIGN.md); why not figment/config/clap/confy: [docs/PRIOR-ART.md](https://github.com/ThinkersJournal/configurant/blob/main/docs/PRIOR-ART.md).
Loading a file and the environment, what each error means, and exit codes: [docs/GUIDE.md](https://github.com/ThinkersJournal/configurant/blob/main/docs/GUIDE.md).
What stays compatible and how to upgrade: [docs/UPGRADING.md](https://github.com/ThinkersJournal/configurant/blob/main/docs/UPGRADING.md).
Licence: MIT OR Apache-2.0.
