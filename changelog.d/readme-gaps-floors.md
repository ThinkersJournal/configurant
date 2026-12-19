kind: gui and tui README gaps, two dependency floors
---
The `configurant-gui` and `configurant-tui` READMEs say what an `enum` and a `list` value need in a schema (`choices` for an enum; a list needs no extra field and its items are comma-separated, `\,` for a comma inside one) and give an example of `--require kv.ttl`. The floors of `zeroize` (1.9.2) in `configurant-secrets` and `getrandom` (0.4.4) in `configurant-web` are raised to the latest release, with a lock refresh. Verified with the workspace tests.
