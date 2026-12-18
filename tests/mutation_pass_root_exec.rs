// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mutation pass 2026-12-18, `src/exec.rs` (`docs/MUTATION.md`): the inline limit, the mode bound, the refusal sentences,
//! a secret reference's `Debug`, and the note about modes on Windows.

use configurant::exec::{ExecPlan, INLINE_LIMIT, Problem, SecretRef, Step, StepAction};

fn mkdir_with(mode: Option<u32>) -> Step {
    Step::new(
        "d",
        "Make a directory",
        StepAction::Mkdir {
            path: "/r/d".into(),
            mode,
        },
    )
}

fn plan(step: Step) -> Result<ExecPlan, configurant::exec::ExecError> {
    ExecPlan::new(vec!["/r".to_owned()], vec![step], &[])
}

#[test]
fn the_inline_limit_is_sixty_four_kibibytes() {
    assert_eq!(INLINE_LIMIT, 65_536);
}

#[test]
fn a_secret_reference_shows_its_name_in_debug() {
    assert_eq!(
        format!("{:?}", SecretRef("db.password".into())),
        "SecretRef(db.password)"
    );
}

#[test]
fn every_problem_has_its_own_sentence() {
    let all = [
        Problem::Empty,
        Problem::DuplicateId,
        Problem::NoRoots,
        Problem::ParentDir,
        Problem::OutsideRoots,
        Problem::TooLarge { bytes: 70_000 },
        Problem::BadHash,
        Problem::BadMode,
        Problem::ZeroTimeout,
        Problem::BadName,
        Problem::SecretValue,
        Problem::IsRoot,
    ];
    let mut seen = std::collections::BTreeSet::new();
    for p in &all {
        let text = p.to_string();
        assert!(!text.is_empty(), "a problem names itself");
        assert!(seen.insert(text), "each problem reads differently");
    }
    assert!(
        Problem::TooLarge { bytes: 70_000 }
            .to_string()
            .starts_with("70000 bytes inline")
    );
}

#[test]
fn the_largest_mode_is_accepted_and_one_more_bit_is_refused() {
    assert!(plan(mkdir_with(Some(0o7777))).is_ok(), "0o7777 is allowed");
    let err = plan(mkdir_with(Some(0o10000))).unwrap_err();
    assert_eq!(err.problem, Problem::BadMode);
}

#[test]
fn the_windows_mode_note_appears_only_when_a_mode_is_given_and_only_on_windows() {
    let with = plan(mkdir_with(Some(0o755))).unwrap().describe();
    let without = plan(mkdir_with(None)).unwrap().describe();
    let has = |d: &configurant::exec::Description| d.notes.iter().any(|n| n.contains("advisory"));
    assert_eq!(has(&with), cfg!(windows));
    assert!(!has(&without), "no mode, no note");
}
