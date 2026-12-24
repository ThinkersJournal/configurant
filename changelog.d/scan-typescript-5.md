kind: the TypeScript scan names the TypeScript 5 requirement
---
When the TypeScript language server stops at start-up because the project's `typescript` package has no `tsserver.js` (TypeScript 7), `configurant-scan` appends the fix to the error: `npm install typescript@5`. The root README and the `configurant-scan` README say the TypeScript scan needs TypeScript 5. Checked with a scan of a small TypeScript project: `typescript@5` gives its three proposals and exit 0.
