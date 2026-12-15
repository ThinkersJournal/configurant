kind: a test pins the GUI and TUI `Transfer` copies together
---
The GUI and TUI each keep a private `Transfer` on purpose (a shared one would be a public API commitment). A new test, `crates/configurant-gui/tests/transfer_copies_agree.rs`, asserts that their shared methods (`needs`, `pair`, `line`) are the same text in both crates, so the two cannot drift apart. It checks that the extraction found all three methods, and it skips outside the workspace. Verified by changing one string in the TUI copy of `line`: the test failed, and passed again once restored. Test only; no code or API change.
