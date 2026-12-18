kind: Tests: the test scratch directories no longer collide when a process id comes round again
---
Three executor test programs (`known_bad_exec`, `known_bad_exec_run`, `known_bad_exec_undo`) named a scratch directory by process id
and never removed it, so a later process with the same id found an earlier run's state file and failed. Measured over 100 runs each with
stale directories seeded for nearby process ids: before the fix 10, 22 and 19 runs failed (the last two on 14 and 10 different tests);
after it, 0, 0 and 0. The executor tests now remove their scratch directory when they end, and the sixteen other process-id directories
(`cli`, `known_bad_keycheck`, and the `gui`, `tui` and `scan` tests) start from an empty directory. `cli` and `known_bad_keycheck` failed
0 of 100 runs either way, because they clean up after themselves. Tests only: nothing in the shipped code changes.
