// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mutation pass 2026-12-19 (`docs/MUTATION.md`): the grace a ready language server gets before a miss is final (`lsp.rs` 124:32, 124:54,
//! 124:65). It needs `rust-analyzer` on the machine, like `real_rust_analyzer.rs`; when it is missing this fails, it does not skip.

use std::path::Path;
use std::time::{Duration, Instant};

use configurant_scan::Resolver;
use configurant_scan::lsp::LspResolver;

const MAIN: &str = "fn main() {\n    let _ = std::env::var(\"REAL_HOST\");\n}\n";

/// A scratch project that is removed when the test ends.
struct Project(std::path::PathBuf);

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn project() -> Project {
    let dir = std::env::temp_dir().join(format!("cfg-scan-grace-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    std::fs::write(dir.join("src/main.rs"), MAIN).unwrap();
    Project(dir)
}

#[test]
fn a_miss_after_the_server_answered_is_final_after_a_short_grace_not_the_whole_wait() {
    let p = project();
    let file: &Path = &p.0.join("src/main.rs");
    let mut ra = LspResolver::start("rust-analyzer", &[], &p.0, Duration::from_secs(300))
        .expect("rust-analyzer must start (rustup component add rust-analyzer rust-src)");
    // A hit first, so the server counts as ready (`std::env::var`: `var` starts at column 22 of line 1).
    let hit = ra.definition(file, MAIN, 1, 22).unwrap();
    assert!(hit.is_some(), "the server resolves `std::env::var`");
    // A position with nothing to resolve (inside the string literal) is a miss: it ends after the grace, which is a few seconds, and
    // neither at once (the grace is dropped) nor only at the 300 s deadline (the grace is never reached).
    let t = Instant::now();
    let miss = ra.definition(file, MAIN, 1, 33).unwrap();
    let took = t.elapsed();
    assert_eq!(miss, None, "nothing to resolve there");
    assert!(
        took >= Duration::from_secs(2),
        "a miss after a hit waits out the grace"
    );
    assert!(took < Duration::from_secs(60), "and not the whole wait");
}
