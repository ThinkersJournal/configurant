// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mutation pass 2026-12-19 (`docs/MUTATION.md`), run on Linux: the two `exec/run.rs` mutants that only a Unix host reaches. The mode a
//! step asks for is applied (not only the owner-only default of a secret file), and an undo that cannot even look at its path says so.
#![cfg(unix)]

use configurant::exec::{
    Content, ExecPlan, Executor, Failure, Host, Secret, ServiceState, Step, StepAction, Undo,
    UndoOutcome,
};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

/// A scratch directory that is removed when the test ends.
struct Root(PathBuf);

impl std::ops::Deref for Root {
    type Target = PathBuf;
    fn deref(&self) -> &PathBuf {
        &self.0
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn root() -> Root {
    static N: AtomicU32 = AtomicU32::new(0);
    let p = std::env::temp_dir().join(format!(
        "configurant-mp-unix-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    Root(p.canonicalize().unwrap())
}

fn s(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

struct NoHost;

impl Host for NoHost {
    fn secret(&self, _: &str) -> Option<Secret> {
        None
    }
    fn content(&self, _: &str) -> Option<Vec<u8>> {
        None
    }
    fn owner_only_acl(&self, _: &Path) -> bool {
        true
    }
    fn service(&self, _: &str, _: ServiceState) -> bool {
        true
    }
}

fn plan(r: &Path, steps: Vec<Step>) -> ExecPlan {
    ExecPlan::new(vec![s(r)], steps, &["canary-never-used"]).unwrap()
}

fn mode_of(p: &Path) -> u32 {
    std::fs::metadata(p).unwrap().permissions().mode() & 0o777
}

#[test]
fn a_plain_file_and_a_directory_get_exactly_the_mode_the_step_asks_for() {
    // `run.rs` 697:5 (`set_mode` replaced by `Ok(())`): a created file would stay at the umask default.
    let r = root();
    let mut dir = Step::new(
        "dir",
        "Make a directory",
        StepAction::Mkdir {
            path: s(&r.join("d")),
            mode: Some(0o750),
        },
    );
    dir.undo = Undo::Remove {
        path: s(&r.join("d")),
    };
    let mut file = Step::new(
        "file",
        "Write a file",
        StepAction::WriteFile {
            path: s(&r.join("d").join("f")),
            mode: Some(0o640),
            content: Content::Inline { text: "x".into() },
        },
    );
    file.undo = Undo::Remove {
        path: s(&r.join("d").join("f")),
    };
    let p = plan(&r, vec![dir, file]);
    let rep = Executor::new(&p, &NoHost, r.join("st"))
        .run(p.hash(), &[])
        .unwrap();
    assert!(rep.ok(&p), "the plan runs");
    assert_eq!(mode_of(&r.join("d")), 0o750, "the directory mode");
    assert_eq!(mode_of(&r.join("d").join("f")), 0o640, "the file mode");
}

#[test]
fn an_undo_that_cannot_look_at_its_path_fails_instead_of_saying_it_is_gone() {
    // `run.rs` 437:23 (the `NotFound` guard forced `true`): a path under a regular file is `ENOTDIR`, not `NotFound`.
    let r = root();
    let mut dir = Step::new(
        "dir",
        "Make a directory",
        StepAction::Mkdir {
            path: s(&r.join("d")),
            mode: None,
        },
    );
    dir.undo = Undo::Remove {
        path: s(&r.join("d")),
    };
    let mut file = Step::new(
        "file",
        "Write a file",
        StepAction::WriteFile {
            path: s(&r.join("d").join("f")),
            mode: None,
            content: Content::Inline { text: "x".into() },
        },
    );
    file.undo = Undo::Remove {
        path: s(&r.join("d").join("f")),
    };
    let p = plan(&r, vec![dir, file]);
    let ex = Executor::new(&p, &NoHost, r.join("st"));
    assert!(ex.run(p.hash(), &[]).unwrap().ok(&p), "the plan runs");
    std::fs::remove_dir_all(r.join("d")).unwrap();
    std::fs::write(r.join("d"), "now a file").unwrap();
    let rep = ex.undo(p.hash()).unwrap();
    let step = rep.steps.iter().find(|x| x.id == "file").unwrap();
    assert!(
        matches!(step.outcome, UndoOutcome::Failed(Failure::Io(_))),
        "the undo of a file under a regular file fails"
    );
}
