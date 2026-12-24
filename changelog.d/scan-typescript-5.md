kind: the TypeScript scan names the TypeScript 5 requirement; tests pin three README statements
---
When the TypeScript language server stops at start-up because the project's `typescript` package has no `tsserver.js` (TypeScript 7), `configurant-scan` appends the fix to the error: `npm install typescript@5`. The root README and the `configurant-scan` README say the TypeScript scan needs TypeScript 5. Checked with a scan of a small TypeScript project: `typescript@5` gives its three proposals and exit 0.

Three README statements have a test of their own, in `tests/known_bad_readme_claims.rs`: a bool flag followed by a separate `false` is refused as an unexpected argument (named by its position), `configurant project --from-env` layers the process environment and without it only the schema defaults show, and the key check reports another type's `value`, `rows` or `explain` call with a literal key as if it were ours. Each test fails when the code under it is changed.

Dependency floors are raised to the newest releases: `thiserror` 2.0.24 (four crates), `redactant` 0.1.25, `secretant` 0.3.9, and `@types/node` 26.6.12 in the scan test servers.
