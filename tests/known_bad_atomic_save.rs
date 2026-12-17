// SPDX-License-Identifier: MIT OR Apache-2.0
//! ROADMAP row 34: saving never truncates the file in place.
use std::fs;

use configurant::edit::save_with_backup;

fn names(dir: &std::path::Path) -> Vec<String> {
    let mut n: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    n.sort();
    n
}

/// Undo a read-only mark, only so the temporary directory can be removed. The one `allow` of this file.
fn make_writable(file: &std::path::Path) {
    let mut p = fs::metadata(file).unwrap().permissions();
    #[allow(
        clippy::permissions_set_readonly_false,
        reason = "only so the temporary directory can be removed"
    )]
    p.set_readonly(false);
    fs::set_permissions(file, p).unwrap();
}

/// A second name for the old file keeps the old bytes only if the save replaced the file instead of
/// truncating and rewriting it.
#[test]
fn the_old_file_is_replaced_never_rewritten_in_place() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("app.toml");
    let witness = dir.path().join("witness");
    fs::write(&file, "a = 1\n").unwrap();
    fs::hard_link(&file, &witness).unwrap();
    save_with_backup(&file, "a = 1\n", "a = 2\n").unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "a = 2\n");
    assert_eq!(fs::read_to_string(&witness).unwrap(), "a = 1\n");
    assert_eq!(names(dir.path()), ["app.toml", "app.toml.bak", "witness"]);
}

#[test]
fn a_failed_save_leaves_no_temporary_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("app.toml");
    fs::create_dir(&file).unwrap();
    // The target is a directory, so the save cannot succeed.
    assert!(save_with_backup(&file, "", "a = 2\n").is_err());
    let left = names(dir.path());
    assert!(!left.iter().any(|n| n.ends_with(".tmp")), "{left:?}");
}

#[cfg(unix)]
#[test]
fn permissions_are_kept_on_the_file_and_its_backup() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("app.toml");
    fs::write(&file, "a = 1\n").unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
    save_with_backup(&file, "a = 1\n", "a = 2\n").unwrap();
    for p in [file, dir.path().join("app.toml.bak")] {
        let mode = fs::metadata(&p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "{}", p.display());
    }
}

#[cfg(unix)]
#[test]
fn a_symlinked_config_file_stays_a_link_and_its_target_is_updated() {
    let dir = tempfile::tempdir().unwrap();
    let real = dir.path().join("real.toml");
    let link = dir.path().join("app.toml");
    fs::write(&real, "a = 1\n").unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    save_with_backup(&link, "a = 1\n", "a = 2\n").unwrap();
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_to_string(&real).unwrap(), "a = 2\n");
}

#[test]
fn a_read_only_file_is_refused_and_left_alone() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("app.toml");
    fs::write(&file, "a = 1\n").unwrap();
    let mut p = fs::metadata(&file).unwrap().permissions();
    p.set_readonly(true);
    fs::set_permissions(&file, p).unwrap();
    let saved = save_with_backup(&file, "a = 1\n", "a = 2\n");
    let text = fs::read_to_string(&file).unwrap();
    make_writable(&file);
    assert!(saved.is_err());
    assert_eq!(text, "a = 1\n");
}

#[test]
fn a_directory_in_the_way_is_named_not_a_file() {
    // Mutation pass 2026-12-16: the `!m.is_file()` guard survived being `false`.
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("app.toml");
    fs::create_dir(&file).unwrap();
    let e = save_with_backup(&file, "", "a = 2\n").unwrap_err();
    assert!(e.contains("is not a file"), "the refusal names the cause");
}

#[test]
fn a_read_only_file_is_named_read_only_and_left_alone() {
    // Mutation pass 2026-12-16: the `readonly()` guard survived being `false`.
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("app.toml");
    fs::write(&file, "a = 1\n").unwrap();
    let mut p = fs::metadata(&file).unwrap().permissions();
    p.set_readonly(true);
    fs::set_permissions(&file, p).unwrap();
    let saved = save_with_backup(&file, "a = 1\n", "a = 2\n");
    make_writable(&file);
    let e = saved.unwrap_err();
    assert!(e.contains("is read-only"), "the refusal names the cause");
    assert_eq!(fs::read_to_string(&file).unwrap(), "a = 1\n");
    assert_eq!(names(dir.path()), ["app.toml"], "no backup was made");
}
