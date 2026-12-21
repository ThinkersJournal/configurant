// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mutation pass 2026-12-20 (`docs/MUTATION.md`): dropping an `LspResolver` asks its server to shut down (`lsp.rs` 135:9, `Drop::drop`
//! replaced by `()`). A fake language server written for Node (already needed by this crate's tests) records the `shutdown` request in a
//! file; no real language server and no process count is involved.

use std::path::{Path, PathBuf};
use std::time::Duration;

use configurant_scan::lsp::LspResolver;

/// Speaks just enough LSP over stdio: it answers `initialize`, notes `shutdown` in the file named by its first argument before it
/// answers, and ends on `exit`.
const FAKE_SERVER: &str = r#"
const fs = require('fs');
const marker = process.argv[2];
let buf = Buffer.alloc(0);
function send(msg) {
  const body = Buffer.from(JSON.stringify(msg));
  process.stdout.write(`Content-Length: ${body.length}\r\n\r\n`);
  process.stdout.write(body);
}
function handle(m) {
  if (m.method === 'initialize') {
    send({ jsonrpc: '2.0', id: m.id, result: { capabilities: {} } });
  } else if (m.method === 'shutdown') {
    fs.appendFileSync(marker, 'shutdown\n');
    send({ jsonrpc: '2.0', id: m.id, result: null });
  } else if (m.method === 'exit') {
    process.exit(0);
  } else if (m.id !== undefined && m.method) {
    send({ jsonrpc: '2.0', id: m.id, result: null });
  }
}
process.stdin.on('data', (chunk) => {
  buf = Buffer.concat([buf, chunk]);
  for (;;) {
    const end = buf.indexOf('\r\n\r\n');
    if (end < 0) return;
    const head = buf.slice(0, end).toString();
    const m = /Content-Length: *(\d+)/i.exec(head);
    const len = m ? parseInt(m[1], 10) : 0;
    if (buf.length < end + 4 + len) return;
    const body = buf.slice(end + 4, end + 4 + len).toString();
    buf = buf.slice(end + 4 + len);
    handle(JSON.parse(body));
  }
});
"#;

/// A scratch directory that is removed when the test ends.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn scratch() -> Scratch {
    let dir = std::env::temp_dir().join(format!("cfg-scan-drop-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    Scratch(dir)
}

fn start(dir: &Path, marker: &Path) -> LspResolver {
    let script = dir.join("fake-server.js");
    std::fs::write(&script, FAKE_SERVER).unwrap();
    LspResolver::start(
        "node",
        &[
            script.to_string_lossy().into_owned(),
            marker.to_string_lossy().into_owned(),
        ],
        dir,
        Duration::from_secs(60),
    )
    .expect("the fake server must start (node is on the PATH for this crate's tests)")
}

#[test]
fn dropping_the_resolver_asks_the_server_to_shut_down() {
    let s = scratch();
    let marker = s.0.join("marker.txt");
    let resolver = start(&s.0, &marker);
    assert!(
        !marker.exists(),
        "no shutdown is asked while the resolver lives"
    );
    drop(resolver);
    let seen = std::fs::read_to_string(&marker).unwrap_or_default();
    assert_eq!(
        seen, "shutdown\n",
        "the server was asked to shut down exactly once, before drop returned"
    );
}
