// SPDX-License-Identifier: MIT OR Apache-2.0
//! The GUI and the TUI each keep a private `Transfer` (kept private on purpose: sharing it would be a
//! public API commitment). Their logic must not drift apart, so this pins that the shared methods
//! (`needs`, `pair`, `line`) are the same text in both crates. Only the fields and `new` may differ
//! (the TUI also holds a spinner counter).

use std::path::Path;

/// The text of `impl Transfer` from its `fn needs` to the end of the impl, with blank lines dropped.
fn shared_methods(src: &str) -> String {
    let start = src
        .find("impl Transfer {")
        .expect("an `impl Transfer` block");
    let body = &src[start..];
    let from = body.find("    fn needs(").expect("fn needs in the impl");
    let end = body.find("\n}\n").expect("the end of the impl");
    body[from..end]
        .lines()
        .filter(|l| !l.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn the_gui_and_tui_transfer_logic_is_the_same_text() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let workspace = here.join("../../Cargo.toml");
    let in_workspace = std::fs::read_to_string(&workspace).is_ok_and(|t| t.contains("[workspace]"));
    if !in_workspace {
        // A packaged copy of this crate has no sibling to compare with; the workspace run is the check.
        eprintln!("not in the workspace: nothing to compare");
        return;
    }
    let gui = std::fs::read_to_string(here.join("src/lib.rs")).unwrap();
    let tui = std::fs::read_to_string(here.join("../configurant-tui/src/lib.rs"))
        .expect("the workspace has configurant-tui");
    let (g, t) = (shared_methods(&gui), shared_methods(&tui));
    // Control: the extraction found the three methods, so equality is not between two empty strings.
    for name in ["fn needs(", "fn pair(", "fn line("] {
        assert!(g.contains(name) && t.contains(name), "{name} not extracted");
    }
    assert_eq!(g, t, "the two private `Transfer` copies have drifted apart");
}
