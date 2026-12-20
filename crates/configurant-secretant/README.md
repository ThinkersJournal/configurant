# configurant-secretant

[SecretAnt](https://crates.io/crates/secretant) as a [ConfigurAnt](https://github.com/ThinkersJournal/configurant)
secret source. A schema value marked `secret = true` may say `source = "secretant:<name>"`; this crate reads `<name>`
from a SecretAnt store when the configuration loads and hands it to `Loader::resolved` (through `Resolved::into_loader`), where it is checked and
redacted like any secret. The environment still overrides it. Design: `docs/SECRET-SOURCES.md`.

Add only this crate and its siblings (`cargo add configurant configurant-secrets configurant-secretant`): it brings the `secretant` version
it was built against, and the `ReadConfig` and `ReadUnlock` below are that version's types, so a second, different `secretant` in your own
`Cargo.toml` gives a type mismatch (`cargo tree -d` shows it). To use the types by name, depend on the same version
`cargo tree -i secretant` reports. A store is made with the `secretant` crate (its command line, `secretant init` then `secretant put NAME`,
or `FileStore` in code); see its README. The schema side is one value:

```toml
[[value]]
key = "api.token"
type = "string"
secret = true
source = "secretant:API_TOKEN"
description = "the API token"
```

with the rest of the schema as in the ConfigurAnt README. If any one name a schema asks for is missing, `resolve` fails as a whole, listing each
(`NotFound` for the missing name).

```rust,no_run
# use std::{collections::BTreeMap, path::PathBuf, time::Duration};
# use configurant::{Loader, Schema};
# use configurant_secretant::SecretAntSource;
# use configurant_secrets::{Sources, resolve};
# use secretant::{ReadConfig, ReadUnlock};
# fn demo(schema: &Schema, path: PathBuf, env: BTreeMap<String, String>) -> Result<(), String> {
let reader = ReadConfig { path, unlock: ReadUnlock::Os, timeout: Duration::from_secs(10) };
let mut sources = Sources::new();
sources.register(Box::new(SecretAntSource::open(reader).map_err(|e| format!("{e:?}"))?)).map_err(|e| format!("{e:?}"))?;
let resolved = resolve(schema, &sources, &env, Duration::from_secs(10)).map_err(|e| format!("{e:?}"))?;
let loader = resolved.into_loader(Loader::new(schema).env(env));
# Ok(())
# }
```

A store without the OS keyring, made and read in code (`ReadUnlock::Passphrase` instead of `ReadUnlock::Os`; the other unlocks are in the `secretant` README),
then built and read back: `.build()` ends the loader, `config.get` returns the text, and `config.value("api.token")` returns a `ConfigValue` that shows
`<redacted>` under `Debug` and `Display` (`.expose()` gives the `Value`).

```rust,no_run
# use std::{collections::BTreeMap, path::Path, time::Duration};
# use configurant::{Loader, Schema};
# use configurant_secretant::SecretAntSource;
# use configurant_secrets::{Sources, resolve};
# use secretant::{FileStore, KdfParams, ReadConfig, ReadUnlock, SecretValue, Store};
# fn demo(schema: &Schema, path: &Path) -> Result<(), String> {
let pass = SecretValue::from_string("a long passphrase".into());
let mut store = FileStore::create_with_params(path, &pass, KdfParams { m_kib: 64, t: 1, p: 1 }).map_err(|e| format!("{e:?}"))?;
store.put("API_TOKEN", SecretValue::from_string("the token".into()), BTreeMap::new()).map_err(|e| format!("{e:?}"))?;
let reader = ReadConfig { path: path.to_path_buf(), unlock: ReadUnlock::Passphrase(pass), timeout: Duration::from_secs(10) };
let mut sources = Sources::new();
sources.register(Box::new(SecretAntSource::open(reader).map_err(|e| format!("{e:?}"))?)).map_err(|e| format!("{e:?}"))?;
let env: BTreeMap<String, String> = BTreeMap::new();
let resolved = resolve(schema, &sources, &env, Duration::from_secs(10)).map_err(|e| format!("{e}"))?;
let config = resolved.into_loader(Loader::new(schema).env(env)).build().map_err(|e| format!("{e}"))?;
let token: String = config.get("api.token").map_err(|e| format!("{e:?}"))?;
# let _ = token;
# Ok(())
# }
```

The store path and how to unlock it are the application's, never the schema's, so a schema holds no machine path
and no passphrase. A failure is a kind only (`NotFound`, `Denied`, `Unreachable`, `Invalid`, `TimedOut`): nothing the
store holds reaches an error. An entry that is not UTF-8 text is `Invalid`; each fetch reads the store file afresh,
so a rotated value (`secretant rotate NAME`, a new version of an existing entry) is seen on the next load.
The tests do that as a `put` on an existing name, the call the CLI makes; the CLI itself is not run by them. The snippet above is compile-checked
(`no_run`: `ReadUnlock::Os` needs the OS keyring, so it is not executed).

Limit: any process running as the same user can do what this adapter does (SecretAnt's own stated limit).

Licensed under MIT OR Apache-2.0.
