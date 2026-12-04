kind: scan assist for Python and TypeScript
---
`configurant-scan --lang python|typescript` (library: `scan_lang`, `Language`) proposes schema entries for `os.getenv`/`os.environ` and `process.env` reads, each confirmed by pyright or typescript-language-server; file types the server cannot be told about make the scan partial. `--write` now saves atomically through `save_with_backup`. Verified against the real servers and with scripted known-bad tests.
