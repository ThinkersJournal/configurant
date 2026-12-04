kind: GUI read by a screen reader
---
ROADMAP row 12: adoption patches for synapsed and AntSpawn, and row 24's WebHostAnt schema fragment, in `docs/adoption/`; rows 10, 12 and 24 updated.

ROADMAP row 8: a CI job runs NVDA against `configurant-gui` and checks what it says. It found that the review screen was silent; the review, schema review, write-without-copying and result screens now focus a summary that is read aloud. New `wgpu` feature of `configurant-gui` draws without OpenGL 2.0 (virtual machines, CI runners).

ROADMAP row 39: schema, fragment and configuration text larger than `MAX_TEXT_BYTES` (1 MiB) is refused by name before parsing (new `SchemaError::TooLarge`). `tests/known_bad_hostile.rs` drives mutated and deeply nested input through load, migrate and the editor; it found no panic.

ROADMAP row 38: `docs/THREAT-MODEL.md`.

ROADMAP row 35: `docs/GUIDE.md` (loading, every load error, exit codes).

ROADMAP row 37: `docs/UPGRADING.md` (compatibility promise and upgrade steps).
ROADMAP row 36: every public item of the library crates is documented (`missing_docs`).

ROADMAP row 41: CI builds and tests on macOS too.
