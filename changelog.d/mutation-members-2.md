kind: Tests: mutation pass over `configurant-tui`, `configurant-gui` and `configurant-scan`
---
Whole-member mutation testing (`cargo mutants --all-features`) of the three front ends, 530 mutants. New tests: the key and hint text
of the terminal front end, the endpoint prompt, the scan screens, the review's restart and plan lines, the command lines' refusals
(`configurant-tui` and `configurant-gui` binaries), and the Rust, Python and TypeScript readers of `configurant-scan` (positions,
defaults, comments, look-alikes). The scan job's `Debug` is shown never to name the schema text. Survivors that no test can tell, and
those that need a terminal, a window or a language server, are named in `docs/MUTATION.md` with the reason. Nothing in the shipped
code changes.
