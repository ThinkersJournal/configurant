# configurant-secrets

Secret sources for [ConfigurAnt](https://github.com/ThinkersJournal/configurant). A schema value marked
`secret = true` may name a source, `source = "<source>:<reference>"`; this crate fetches the secret by that
reference at load time and hands it to `Loader::resolved`, where it is checked and redacted like any secret.
The environment still overrides it, and a file, the command line and a default stay refused. Design:
`docs/SECRET-SOURCES.md`.

```rust,no_run
use std::{collections::BTreeMap, time::Duration};
use configurant::{Loader, Schema};
use configurant_secrets::{FileSource, Sources, resolve};

fn main() -> Result<(), String> {
    let schema = Schema::parse(r#"
[project]
name = "demo"
version = "1"
summary = "demo"
schema_version = 1

[[value]]
key = "db.password"
type = "string"
secret = true
env = "APP_DB_PASSWORD"
source = "file:db_password"
description = "the database password"
"#).map_err(|e| format!("{e:?}"))?;
    let env: BTreeMap<String, String> = std::env::vars().collect();
    let mut sources = Sources::new();
    if let Some(files) = FileSource::from_env(&env) {
        sources.register(Box::new(files)).map_err(|e| format!("{e:?}"))?;
    }
    let resolved = resolve(&schema, &sources, &env, Duration::from_secs(5)).map_err(|e| format!("{e:?}"))?;
    let config = resolved.into_loader(Loader::new(&schema).env(env)).build().map_err(|e| format!("{e:?}"))?;
    let password: String = config.get("db.password").map_err(|e| format!("{e:?}"))?;
    println!("the password has {} characters", password.len());
    Ok(())
}
```

`config.get` returns the secret as a plain `String`; `config.value("db.password")` returns a `ConfigValue` that shows `<redacted>` under `Debug` and `Display` (`.expose()` gives the `Value`). Run it with `CONFIGURANT_SECRETS_DIR=<a directory holding a file named db_password>`. With the variable unset, no source is registered and `resolve`
says the source `file` is unknown. `env = "APP_DB_PASSWORD"` is the variable that overrides the source. Your own source is a type that
implements the source trait and is registered the same way.

A source returns only a `SecretValue` or a failure kind (`NotFound`, `Denied`, `Unreachable`, `Invalid`, `Empty`); it cannot put text
in an error, so no error carries what a source received. A source that does not answer in time is `TimedOut`. `SourceFailure` implements `Display` (and `Debug`), and so does `ResolveErrors`, which names each key and kind. `resolve` refuses a name that is not bare (`../x`, `sub/x`, an absolute path) before any fetch, as `ResolveError::BadReference` ("has a reference `../x` that source `file` does not accept"); a missing file is `NotFound`, text that is too large or not UTF-8 is `Invalid`, and `FileSource` itself answers `Denied` if it is asked for a name that is not bare.
One source is built in, `FileSource` (`source = "file:<name>"`): it reads `<name>` from the directory named by
`CONFIGURANT_SECRETS_DIR`, a bare file name only, at most 64 KiB of UTF-8, a symlink only if it stays inside the
directory, and on Unix only a file with no group or other permission bits. An empty file is refused as `Empty` unless `FileSource::allow_empty(true)` or `CONFIGURANT_ALLOW_EMPTY_SECRETS=1`. On Windows a file that an account other than its owner, you, `SYSTEM` or `Administrators` may read or change is refused; see
`docs/SECRET-SOURCES.md` section 4b. The vault wrapper already delivers an environment variable, so there is no `vault`
source, and the SecretAnt adapter is its own crate, `configurant-secretant`.

Limit: any process running as the same user can read what this process can. `SecretValue` is wiped on drop, but
the loader's copy inside the `Config` is not.

Licensed under MIT OR Apache-2.0.
