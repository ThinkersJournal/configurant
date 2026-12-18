// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mutation pass 2026-12-18, `src/exec/run.rs` (`docs/MUTATION.md`): the trait defaults a host that implements nothing gets, the secret's
//! `Debug`, every refusal's sentence, and `Report::ok` over a run that stopped early.

use configurant::exec::{
    Check, Content, ExecPlan, Executor, Failure, Host, Report, RunError, Secret, ServiceState,
    Step, StepAction, StepStatus, Undo, UndoOutcome, sha256_hex,
};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

/// A scratch directory that is removed when the test ends, so the temp folder does not fill with state files.
struct Root(PathBuf);

impl std::ops::Deref for Root {
    type Target = PathBuf;
    fn deref(&self) -> &PathBuf {
        &self.0
    }
}

impl AsRef<std::path::Path> for Root {
    fn as_ref(&self) -> &std::path::Path {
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
        "configurant-mp-run-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    // A process id can come round again: start from an empty directory, never one an older run left a state file in.
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    Root(p.canonicalize().unwrap())
}

fn s(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

fn plan(r: &Path, steps: Vec<Step>) -> ExecPlan {
    ExecPlan::new(vec![s(r)], steps, &[]).unwrap()
}

fn mkdir(id: &str, path: &Path) -> Step {
    let mut st = Step::new(
        id,
        "Make a directory",
        StepAction::Mkdir {
            path: s(path),
            mode: None,
        },
    );
    st.undo = Undo::Remove { path: s(path) };
    st
}

fn inline(id: &str, path: &Path, text: &str) -> Step {
    let mut st = Step::new(
        id,
        "Write a file",
        StepAction::WriteFile {
            path: s(path),
            mode: None,
            content: Content::Inline { text: text.into() },
        },
    );
    st.undo = Undo::Remove { path: s(path) };
    st
}

fn script(unix: &str, windows: &str) -> Vec<String> {
    if cfg!(windows) {
        vec!["cmd".into(), "/C".into(), windows.into()]
    } else {
        vec!["sh".into(), "-c".into(), unix.into()]
    }
}

struct Bare;

impl Host for Bare {
    fn secret(&self, _name: &str) -> Option<Secret> {
        None
    }
}

#[test]
fn a_host_that_implements_only_secret_declines_everything_else() {
    let h = Bare;
    assert!(h.content("abc").is_none(), "no content by default");
    assert!(
        !h.owner_only_acl(Path::new("/x")),
        "no owner-only ACL by default"
    );
    assert!(
        !h.service("svc", ServiceState::Up),
        "a service is declined by default"
    );
}

#[test]
fn a_secret_shows_as_redacted_in_debug() {
    let shown = format!("{:?}", Secret::new("hunter2-canary-9f3a"));
    assert_eq!(shown, "Secret(<redacted>)");
}

#[test]
fn every_failure_has_its_own_sentence() {
    let all = [
        Failure::OutsideRoots,
        Failure::Symlink,
        Failure::WrongKind,
        Failure::OverwriteRefused,
        Failure::SecretUnavailable { name: "k".into() },
        Failure::ContentUnavailable,
        Failure::ContentHashMismatch,
        Failure::AclRequired,
        Failure::ServiceDeclined,
        Failure::CommandFailed { code: Some(3) },
        Failure::CommandFailed { code: None },
        Failure::Timeout,
        Failure::VerifyFailed,
        Failure::Changed,
        Failure::NotEmpty,
        Failure::NotOurs,
        Failure::Io(std::io::ErrorKind::NotFound),
    ];
    let mut seen = std::collections::BTreeSet::new();
    for f in &all {
        let text = f.to_string();
        assert!(!text.is_empty(), "a failure names itself");
        assert!(seen.insert(text), "each failure reads differently");
    }
    assert_eq!(
        Failure::CommandFailed { code: Some(3) }.to_string(),
        "the program exited with status 3"
    );
}

#[test]
fn a_report_with_no_steps_is_not_ok_for_a_plan_that_has_one() {
    let plan = ExecPlan::new(
        vec!["/r".to_owned()],
        vec![Step::new(
            "a",
            "Write a file",
            StepAction::WriteFile {
                path: "/r/f".into(),
                mode: None,
                content: Content::Inline { text: "x".into() },
            },
        )],
        &[],
    )
    .unwrap();
    assert!(!Report { steps: vec![] }.ok(&plan), "nothing ran yet");
}

#[test]
fn a_run_error_reads_as_its_own_sentence() {
    let a = RunError::HashMismatch.to_string();
    let b = RunError::StateMismatch.to_string();
    assert!(a.contains("nothing was run"));
    assert!(b.contains("remove it to start over"));
    assert_eq!(RunError::State("x".into()).to_string(), "state file: x");
}

#[test]
fn an_executor_debug_names_the_plan_hash() {
    let r = root();
    let p = plan(&r, vec![mkdir("d", &r.join("d"))]);
    let ex = Executor::new(&p, &Bare, r.join("st"));
    let shown = format!("{ex:?}");
    assert!(shown.contains("Executor"));
    assert!(shown.contains(p.hash()));
}

#[test]
fn a_state_path_that_cannot_be_read_is_an_error_and_not_a_fresh_start() {
    let r = root();
    let state = r.join("st");
    std::fs::create_dir_all(&state).unwrap();
    let p = plan(&r, vec![mkdir("d", &r.join("d"))]);
    let got = Executor::new(&p, &Bare, &state).run(p.hash(), &[]);
    assert!(matches!(got, Err(RunError::State(_))), "unreadable state");
    assert!(!r.join("d").exists(), "nothing ran");
}

#[test]
fn undoing_a_path_that_is_already_gone_is_undone_and_not_a_failure() {
    let r = root();
    let p = plan(&r, vec![inline("a", &r.join("f"), "x")]);
    let ex = Executor::new(&p, &Bare, r.join("st"));
    assert!(ex.run(p.hash(), &[]).unwrap().ok(&p));
    std::fs::remove_file(r.join("f")).unwrap();
    let rep = ex.undo(p.hash()).unwrap();
    assert_eq!(rep.steps[0].outcome, UndoOutcome::Undone);
}

#[test]
fn an_undo_pointing_at_another_directory_is_not_ours() {
    let r = root();
    std::fs::create_dir_all(r.join("other")).unwrap();
    let mut st = mkdir("d", &r.join("made"));
    st.undo = Undo::Remove {
        path: s(&r.join("other")),
    };
    let p = plan(&r, vec![st]);
    let ex = Executor::new(&p, &Bare, r.join("st"));
    assert!(ex.run(p.hash(), &[]).unwrap().ok(&p));
    let rep = ex.undo(p.hash()).unwrap();
    assert_eq!(rep.steps[0].outcome, UndoOutcome::Left(Failure::NotOurs));
    assert!(r.join("other").exists(), "the other directory stays");
}

#[test]
fn an_undo_pointing_at_another_file_is_not_ours_even_with_the_same_content() {
    let r = root();
    std::fs::write(r.join("other"), "same").unwrap();
    let mut st = inline("a", &r.join("made"), "same");
    st.undo = Undo::Remove {
        path: s(&r.join("other")),
    };
    let p = plan(&r, vec![st]);
    let ex = Executor::new(&p, &Bare, r.join("st"));
    assert!(ex.run(p.hash(), &[]).unwrap().ok(&p));
    let rep = ex.undo(p.hash()).unwrap();
    assert_eq!(rep.steps[0].outcome, UndoOutcome::Left(Failure::NotOurs));
    assert!(r.join("other").exists(), "the other file stays");
}

#[test]
fn a_file_check_holds_only_for_its_own_hash_in_either_case() {
    let r = root();
    let f = r.join("have");
    std::fs::write(&f, "x").unwrap();
    let good = sha256_hex(b"x");
    let mut results = Vec::new();
    for hash in [good.clone(), good.to_ascii_uppercase(), sha256_hex(b"y")] {
        let mut st = mkdir("d", &r.join("d"));
        st.check = Some(Check::FileHash {
            path: s(&f),
            sha256: hash,
        });
        let p = plan(&r, vec![st]);
        let rep = Executor::new(&p, &Bare, r.join(format!("st{}", results.len())))
            .run(p.hash(), &[])
            .unwrap();
        results.push(rep.steps[0].skipped);
    }
    assert_eq!(results, vec![true, true, false]);
}

#[test]
fn a_command_check_holds_only_when_the_program_exits_zero() {
    let r = root();
    let mut results = Vec::new();
    for code in ["exit 0", "exit 3"] {
        let mut st = mkdir("d", &r.join("d"));
        st.check = Some(Check::CommandOk {
            argv: script(code, code),
        });
        let p = plan(&r, vec![st]);
        let rep = Executor::new(&p, &Bare, r.join(format!("st{}", results.len())))
            .run(p.hash(), &[])
            .unwrap();
        results.push(rep.steps[0].skipped);
    }
    assert_eq!(results, vec![true, false]);
}

#[test]
fn a_directory_step_refuses_a_file_in_its_way_and_accepts_a_directory() {
    let r = root();
    std::fs::write(r.join("file"), "x").unwrap();
    std::fs::create_dir_all(r.join("dir")).unwrap();
    let p = plan(&r, vec![mkdir("f", &r.join("file"))]);
    let rep = Executor::new(&p, &Bare, r.join("st1"))
        .run(p.hash(), &[])
        .unwrap();
    assert_eq!(rep.steps[0].failure, Some(Failure::WrongKind));
    let p = plan(&r, vec![mkdir("d", &r.join("dir"))]);
    let rep = Executor::new(&p, &Bare, r.join("st2"))
        .run(p.hash(), &[])
        .unwrap();
    assert!(rep.ok(&p), "an existing directory is fine");
}

#[test]
fn a_file_step_refuses_a_directory_in_its_way() {
    let r = root();
    std::fs::create_dir_all(r.join("dir")).unwrap();
    let p = plan(&r, vec![inline("a", &r.join("dir"), "x")]);
    let rep = Executor::new(&p, &Bare, r.join("st"))
        .run(p.hash(), &[])
        .unwrap();
    assert_eq!(rep.steps[0].failure, Some(Failure::WrongKind));
    assert_eq!(rep.steps[0].status, StepStatus::Failed);
}
