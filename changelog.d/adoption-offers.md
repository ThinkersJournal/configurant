kind: GUI read by a screen reader
---
ROADMAP row 12: adoption patches for synapsed and AntSpawn, and row 24's WebHostAnt schema fragment, in `docs/adoption/`; rows 10, 12 and 24 updated.

ROADMAP row 8: a CI job runs NVDA against `configurant-gui` and checks what it says. It found that the review screen was silent; the review, schema review, write-without-copying and result screens now focus a summary that is read aloud. New `wgpu` feature of `configurant-gui` draws without OpenGL 2.0 (virtual machines, CI runners).
