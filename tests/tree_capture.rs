//! What a recursive `remember` does and doesn't pick up from disk.
mod common;

use common::Env;
use std::os::unix::fs::symlink;

/// Links are out of scope for capture. Following them pulled in content
/// from outside the tree, and a link to an ancestor recursed until the OS
/// gave up.
#[test]
fn symlinks_inside_a_tree_are_skipped_not_followed() {
    let env = Env::new();
    env.write("outside.txt", b"not part of the tree");
    env.write("app/real.txt", b"real");
    symlink(env.path("outside.txt"), env.path("app/file-link")).unwrap();
    symlink(env.path("app"), env.path("app/loop")).unwrap();

    env.ok(&["remember", "-r", "app"]);

    assert_eq!(env.entry_names("app"), ["real.txt"]);
}

#[test]
fn the_workspace_locator_is_never_captured() {
    let env = Env::new();
    env.write("f.txt", b"hi");

    env.ok(&["remember", "-r", ".", "--as", "all"]);

    assert_eq!(env.entry_names("all"), ["f.txt"]);
}

/// Linux only: macOS filesystems reject these names outright.
#[cfg(target_os = "linux")]
#[test]
fn a_non_utf8_name_is_refused_rather_than_merged_with_another() {
    use std::{ffi::OsStr, fs, os::unix::ffi::OsStrExt};

    let env = Env::new();
    fs::create_dir(env.path("app")).unwrap();
    fs::write(env.path("app").join(OsStr::from_bytes(b"\xfe")), b"1").unwrap();
    fs::write(env.path("app").join(OsStr::from_bytes(b"\xff")), b"2").unwrap();

    let err = env.fail(&["remember", "-r", "app"]);
    assert!(err.contains("UTF-8"), "unhelpful error: {err}");
}
