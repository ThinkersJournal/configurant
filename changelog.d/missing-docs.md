kind: every public item documented
---
ROADMAP row 36: every public item of the library crates is documented, enforced by `#![warn(missing_docs)]` (CI builds with `-D warnings`). Also a `configurant-scan` test fixture builds its stand-in secret default at run time, so the secret scan no longer reads the source as holding one (SEC-002).
