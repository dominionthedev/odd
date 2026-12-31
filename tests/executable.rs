//! The executable bit survives being moved between trees, where the
//! original binding's full mode is out of reach.
mod common;

use common::Env;
use std::fs;
use std::os::unix::fs::PermissionsExt;

fn with_app() -> Env {
    let env = Env::new();
    env.write("app/run", b"#!/bin/sh\n");
    env.write("app/notes", b"text");
    chmod(&env, "app/run", 0o755);
    env.ok(&["remember", "-r", "app"]);
    env
}

fn chmod(env: &Env, rel: &str, mode: u32) {
    fs::set_permissions(env.path(rel), fs::Permissions::from_mode(mode)).unwrap();
}

fn executable(env: &Env, rel: &str) -> bool {
    let mode = fs::metadata(env.path(rel)).unwrap().permissions().mode();
    mode & 0o100 != 0
}

/// Resurrects `name` to a fresh `out` and reports on one file in it.
fn restored(env: &Env, name: &str, file: &str) -> bool {
    env.ok(&["resurrect", name, "--dest", "out"]);
    executable(env, file)
}

#[test]
fn graft_keeps_it() {
    let env = with_app();
    env.ok(&["graft", "kit", "go=app/run", "doc=app/notes", "sub=app"]);
    assert!(restored(&env, "kit", "out/go"));
    assert!(executable(&env, "out/sub/run"));
    assert!(!executable(&env, "out/doc"));
}

#[test]
fn derive_keeps_it_through_a_rename_and_takes_it_from_a_replacement() {
    let env = with_app();
    let args = ["derive", "app", "--as", "new", "--rename", "run=go"];
    env.ok(&[&args[..], &["--replace", "notes=app/run"]].concat());
    assert!(restored(&env, "new", "out/go"));
    assert!(executable(&env, "out/notes"));
}

#[test]
fn project_and_ungraft_keep_it() {
    let env = with_app();
    env.ok(&["project", "app", "--include", "run,notes", "--as", "part"]);
    env.ok(&["ungraft", "part", "notes"]);
    assert!(restored(&env, "part", "out/run"));
}

#[test]
fn splice_keeps_it_and_passes_it_on() {
    let env = with_app();
    env.ok(&["splice", "app", "run", "--as", "script"]);
    env.ok(&["graft", "kit", "go=script"]);
    env.ok(&["resurrect", "script", "--dest", "alone"]);
    assert!(executable(&env, "alone"));
    assert!(restored(&env, "kit", "out/go"));
}

/// Same bytes, so the object is the same; only the tree tells them apart.
#[test]
fn the_tree_overrules_a_child_binding_that_disagrees() {
    let env = with_app();
    chmod(&env, "app/run", 0o644);
    env.ok(&["remember", "app/run", "--as", "app/run"]);
    assert!(restored(&env, "app", "out/run"));
}

#[test]
fn overwriting_with_a_plain_file_clears_it() {
    let env = with_app();
    env.ok(&["graft", "kit", "f=app/notes"]);
    env.write("out/f", b"old");
    chmod(&env, "out/f", 0o755);
    env.ok(&["resurrect", "kit", "--dest", "out", "--force"]);
    assert!(!executable(&env, "out/f"));
}

/// Without the object there is no telling what the entry even is.
#[test]
fn an_id_that_is_not_in_the_store_cannot_be_grafted() {
    let env = Env::new();
    let err = env.fail(&["graft", "kit", &format!("f={}", "a".repeat(64))]);
    assert!(err.contains("no such object"), "got: {err}");
}
