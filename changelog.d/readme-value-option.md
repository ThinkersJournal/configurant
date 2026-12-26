kind: the README says what `config.value` returns and that `keys` needs an existing directory
---
The README names the return type of `config.value("api.token")`, `Option<ConfigValue>` (`None` when no layer set the key), and says the source directory given to `configurant keys` must exist. `tests/known_bad_readme_claims.rs` pins both. `docs/FRESH-EYES-TRIAL.md` records a registry trial of 0.15.7: install, quickstart, layering, the bool flag, every Reference command and a secret search ran as written.
