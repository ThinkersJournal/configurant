kind: screen-reader CI title check
---
The `screen-reader` job failed on `main` at 0c41afd: NVDA said the window title without the `window` role, and the
check required both. It now requires the title alone. Verified against that run's speech: the old pattern rejects it,
the new one accepts it, and the new one rejects it with the title changed.
