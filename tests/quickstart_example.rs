// SPDX-License-Identifier: MIT OR Apache-2.0
//! The README and hub-card example (`examples/quickstart.rs`) is run here, so it cannot go stale.
#![allow(
    dead_code,
    reason = "include! pulls in examples/quickstart.rs, whose main is not called here"
)]

include!("../examples/quickstart.rs");

#[test]
fn the_quickstart_example_runs() {
    main();
}

/// The README's first code block must be the example, line for line (minus the SPDX header).
#[test]
fn the_readme_snippet_is_the_example() {
    let readme = include_str!("../README.md").replace("\r\n", "\n");
    let start = readme
        .find("```rust\n")
        .expect("README opens with a rust block")
        + 8;
    let end = start + readme[start..].find("```").expect("block closes");
    let snippet = readme[start..end].trim_end();
    let example = include_str!("../examples/quickstart.rs").replace("\r\n", "\n");
    let body = example.split_once('\n').expect("SPDX line").1.trim_end();
    assert_eq!(
        snippet, body,
        "README hello-world drifted from examples/quickstart.rs"
    );
}

/// The hub card names a line range of the example. It must start after the SPDX header and end on the
/// example's last line, so the snippet the hub shows is the whole program, closing brace included.
/// (The 2026-12-16 hub trial found `[2, 10]`, which stopped one line short of the final `}`.)
#[test]
fn the_card_range_is_the_whole_example() {
    let card: toml::Table = include_str!("../easyants-card.toml")
        .parse()
        .expect("the card is TOML");
    assert_eq!(
        card["example_path"].as_str(),
        Some("examples/quickstart.rs")
    );
    let lines = card["example_lines"].as_array().expect("example_lines");
    let (first, last) = (
        usize::try_from(lines[0].as_integer().unwrap()).unwrap(),
        usize::try_from(lines[1].as_integer().unwrap()).unwrap(),
    );
    let example = include_str!("../examples/quickstart.rs").replace("\r\n", "\n");
    let all: Vec<&str> = example.trim_end().lines().collect();
    assert_eq!(first, 2, "the range starts right after the SPDX header");
    assert_eq!(
        last,
        all.len(),
        "the range must end on the last line of the example"
    );
    assert_eq!(all[last - 1], "}", "and that line closes `main`");
    let shown = all[first - 1..last].join("\n");
    assert_eq!(
        shown.matches('{').count(),
        shown.matches('}').count(),
        "braces balance in the shown snippet"
    );
}
