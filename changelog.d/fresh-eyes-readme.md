kind: README: loading layers, schema and file examples, scanner use
---
**Correction.** The README of the published versions 0.5.16 through 0.8.14 (including 0.8.13 and 0.8.14) said of its
hello-world that a `--flag`, an environment variable or a config file would change the value. That was false: loading of
environment variables, flags and files is not automatic. The library reads nothing by itself; your code must hand each
layer to the loader with `.file(name, text)`, `.env(map)` and `.cli(args)`. Found by a fresh-eyes trial
(`docs/FRESH-EYES-TRIAL.md`). The README, crate description and crate documentation now say so, with
a worked "In your own project" section and scanner instructions. No code change. ROADMAP rows 42 to 45 hold the gaps that need code; adoption status is in `docs/adoption/README.md`.
