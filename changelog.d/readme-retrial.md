kind: README gaps found by a registry re-read at 0.15.0
---
Seven READMEs say more of what a stranger needs. The root README shows `config.value("api.token")` and what it returns and says the `explain` example uses the
example schema's own variable. The `configurant-gui` and `configurant-tui` READMEs give the install line, say `--file` is required and how to quit. The
`configurant-scan` README says which default forms it finds. The `configurant-secrets` README says `config.value` returns a `ConfigValue` that shows `<redacted>`
under `Debug` and `Display`, that the failure types implement `Display`, and which kind a name with a path in it gives. The `configurant-secretant` README has a
compile-checked example that makes a store with a passphrase, resolves, builds and reads the value back. The `configurant-web` README links the schema format and
says how the redirect shows the session path and which events the JSON API takes. `docs/FRESH-EYES-TRIAL.md` records the 0.15.0 re-trial: scan yes, tui yes with
caveats, gui yes with gaps, secretant no, and root, secrets and web not completed because they never got a build slot. Docs only; no source change; the doc tests for secrets, web and secretant pass.
