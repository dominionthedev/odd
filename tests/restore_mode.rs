mod common;

use common::Env;
use std::fs;
use std::os::unix::fs::PermissionsExt;

fn chmod(env: &Env, rel: &str, mode: u32) {
    fs::set_permissions(env.path(rel), fs::Permissions::from_mode(mode)).unwrap();
}

fn mode(env: &Env, rel: &str) -> u32 {
    fs::metadata(env.path(rel)).unwrap().permissions().mode() & 0o7777
}

#[test]
fn an_executable_comes_back_executable() {
    let env = Env::new();
    env.write("run.sh", b"#!/bin/sh\n");
    chmod(&env, "run.sh", 0o750);
    env.ok(&["remember", "run.sh"]);
    fs::remove_file(env.path("run.sh")).unwrap();

    env.ok(&["resurrect", "run.sh"]);

    assert_eq!(mode(&env, "run.sh"), 0o750);
}

/// Same bytes, different modes: each must come from its own binding. The
/// read-only directory also has to be filled before its mode is applied.
#[test]
fn a_tree_restores_the_mode_of_everything_in_it() {
    let env = Env::new();
    env.write("app/bin/run", b"same");
    env.write("app/bin/secret", b"same");
    chmod(&env, "app/bin/run", 0o755);
    chmod(&env, "app/bin/secret", 0o600);
    chmod(&env, "app/bin", 0o555);
    env.ok(&["remember", "-r", "app"]);

    env.ok(&["resurrect", "app", "--dest", "copy"]);

    let restored = ["copy/bin", "copy/bin/run", "copy/bin/secret"].map(|p| mode(&env, p));
    // Writable again, or the tempdir can't be cleaned up.
    chmod(&env, "app/bin", 0o755);
    chmod(&env, "copy/bin", 0o755);
    assert_eq!(restored, [0o555, 0o755, 0o600]);
}
