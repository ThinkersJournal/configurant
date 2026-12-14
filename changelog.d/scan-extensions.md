kind: Scan assist reads every TypeScript and JavaScript extension
---
`configurant-scan --lang typescript` now scans `.tsx .jsx .mts .cts .mjs .cjs` as well as `.ts .js`; before, it listed them and reported the scan as partial. Needs `lsp-bridge` 0.4.4 (was 0.4.0), which tells the language server what these files are. Verified with the real TypeScript server: with 0.4.0 the new test leaves four of six reads unresolved. Also: internal notes removed from the repository; ROADMAP and HANDOFF updated to match.
