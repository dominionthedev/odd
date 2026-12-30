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
