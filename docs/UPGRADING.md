<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Upgrading, and what stays compatible

## The promise

- **Pre-1.0, the second number is the breaking number.** A release that breaks changes it (0.10.x to 0.11.0); a change
  of only the third number is meant to be compatible, so `configurant = "0.11"` is a safe requirement. A break that
  slips into one is a bug: report it.
- Every `configurant*` crate of a release has the **same version number**; use matching ones.
- A breaking change is marked **Breaking** in [CHANGELOG.md](../CHANGELOG.md) with what to do, and listed below.
- A type marked `#[non_exhaustive]` (the error enums among them) may gain variants or fields in a compatible
  release, so keep a wildcard arm in a `match`. Not every public type is marked; adding to an unmarked one is a
  breaking change.
- Not covered: the exact wording of error messages, `Debug` output, and the layout of the front ends' screens.
- The minimum Rust version (`rust-version`, now 1.95) may rise in a release; it follows the dependencies.
- Security fixes go to the latest line; see [SECURITY.md](../SECURITY.md). No support period is promised.
- No date is set for 1.0.

Files have their own versions: `schema_version` (the schema's format, `1`), `config_version` (your configuration
file's, carried by `configurant migrate`) and the module interface version (1 and 2 are accepted).

## What to change, newest first

Read every section above the line you are leaving.

| Upgrading to | Who is affected | Do |
|---|---|---|
| 0.17 | Code matching `configurant_tui::Effect` or `configurant_gui::Effect` exhaustively | Handle `Effect::Migrate(text)`: save `text` over the file with `configurant::edit::save_with_backup` and call `App::migrated`. It is only returned after `App::with_file_text`. |
| 0.15 | Code calling `Config::value` | It returns a `ConfigValue`: read the value with `.expose()` (`&Value`), and use `.is_secret()` and `.type_of()` as needed. `Config::get`, `rows` and `map` are unchanged. |
| 0.14 | Code using `configurant::persistant` | Move your own `persistant` dependency to 0.30: `Durability`, `EndpointSpec` and `Endpoint` are re-exported from it. Read its 0.29 to 0.30 changelog entries. |
| 0.13 | Code using `configurant::persistant` | Move your own `persistant` dependency to 0.29: `Durability`, `EndpointSpec` and `Endpoint` are re-exported from it. Read its 0.22 to 0.29 changelog entries. |
| 0.12 | Code embedding `configurant-gui`'s `App` | `App::ui` takes `&mut egui::Ui` from `egui` 0.38: move your own `egui` (and `eframe`) dependency to 0.38. |
| 0.11 | Deployments whose `file` secret source reads an empty file | An empty secret file is now refused (`SourceFailure::Empty`). Put a value in it, or opt in with `FileSource::allow_empty(true)` or `CONFIGURANT_ALLOW_EMPTY_SECRETS=1`. |
| 0.10 | Code using `configurant::persistant` | Move your own `persistant` dependency to 0.21 and read its 0.20.0 and 0.21.0 changelog entries (`persistant-sqlx` no longer enables sqlx's `chrono` feature). |
| 0.9 | Code using `configurant::persistant`, and deployments that open a SQL database through it | Move your own `persistant` dependency to 0.19. For a server without TLS add `?sslmode=disable` (MySQL: `?ssl-mode=DISABLED`) to its URL. |
| 0.8 | Code using `configurant::persistant` (persistant 0.17) | Replace the deprecated `Endpoint::Url` with `Endpoint::Secret(ConnectionSecret::literal(url))` or `Endpoint::url_env(name)`. |
| 0.7 | `Config::deserialize` users | A table with nothing set is no longer created: an `Option` struct is now `None`; mark a non-`Option` struct whose keys can all be unset `#[serde(default)]`. |
| 0.6 | Callers of `configurant-web`'s HTTP routes | Routes live under `/s/<session>/`, taken from the launch address's redirect; there is no cookie. The Rust API is unchanged. |
| 0.5 | Rust code reading `ValueDef::min`/`max` or `OutOfRange` bounds | They are `Option<Bound>` (`Int` or `Float`), not `Option<f64>`. |
| 0.4 | Schemas with a `provider` and a `default` | A registered module now checks the default too; fix a default it rejects. |
| 0.3 | List values from the environment or command line containing `\,` or `\` | `\,` is a literal comma and `\` one backslash; double them to keep the old reading. Files are unaffected. |
| 0.2 | A schema with a value named `config_version` | The name is reserved; rename the value. |

0.3.0 was never published to crates.io; its change arrived there with 0.4.0.

`CHANGELOG.md` has the full entry for each.
