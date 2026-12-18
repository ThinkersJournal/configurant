kind: Mutation testing: the leftovers of the window and the terminal
---
Tests only, no shipped code changed. The scroll heights of the `gui` value and proposal lists and the spacer row of the `tui` proposal
list are now pinned by tests (6 mutants, 6 caught on a proof rerun); the mutants that no test in this build can reach (the window and
terminal entry points, a URL backend, a language server, a double click) are named with their reasons in `docs/MUTATION.md`.
