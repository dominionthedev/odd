mod common;

use common::Env;
use std::fs;

/// The recorded path has to mean the same thing from any directory, or
/// `resurrect` writes the file wherever the shell happens to be.
#[test]
fn resurrect_from_another_directory_restores_to_the_original_place() {
    let env = Env::new();
    env.write("sub/f.txt", b"hi");
    assert!(env.run_in("sub", &["remember", "f.txt"]).status.success());
    fs::remove_file(env.path("sub/f.txt")).unwrap();

    env.ok(&["resurrect", "f.txt"]);

    assert_eq!(fs::read(env.path("sub/f.txt")).unwrap(), b"hi");
    assert!(!env.path("f.txt").exists(), "restored relative to the cwd");
}

#[test]
fn remembering_dot_uses_the_directory_name() {
    let env = Env::new();
    env.write("app/f.txt", b"hi");
    let out = env.run_in("app", &["remember", "-r", "."]);
    assert!(out.status.success());

    env.ok(&["show", "app/f.txt"]);
}
