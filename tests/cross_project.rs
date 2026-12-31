//! `project:name` reaches into another project's namespace.
mod common;

use common::Env;
use std::fs;
use std::os::unix::fs::PermissionsExt;

/// The test project plus a second one, `web`, with a remembered tree.
fn with_web() -> Env {
    let env = Env::new();
    env.write("web/app/run", b"web's");
    fs::set_permissions(env.path("web/app/run"), PermissionsExt::from_mode(0o750)).unwrap();
    assert!(env.run_in("web", &["init"]).status.success());
    let out = env.run_in("web", &["remember", "-r", "app"]);
    assert!(out.status.success());
    env
}

#[test]
fn graft_can_use_another_projects_files() {
    let env = with_web();
    env.write("mine", b"mine");
    env.ok(&["remember", "mine"]);

    env.ok(&["graft", "kit", "tool=web:app/run", "own=mine"]);

    env.ok(&["resurrect", "kit", "--dest", "out"]);
    assert_eq!(fs::read(env.path("out/tool")).unwrap(), b"web's");
    assert_eq!(fs::read(env.path("out/own")).unwrap(), b"mine");
}

#[test]
fn resurrecting_another_projects_tree_restores_its_modes() {
    let env = with_web();

    env.ok(&["resurrect", "web:app", "--dest", "copy"]);

    let mode = fs::metadata(env.path("copy/run")).unwrap().permissions();
    assert_eq!(mode.mode() & 0o777, 0o750);
}

#[test]
fn a_local_name_with_a_colon_wins() {
    let env = with_web();
    env.write("local", b"local");
    env.ok(&["remember", "local", "--as", "web:app/run"]);

    env.ok(&["resurrect", "web:app/run", "--dest", "out"]);

    assert_eq!(fs::read(env.path("out")).unwrap(), b"local");
}

#[test]
fn a_missing_name_says_where_it_looked() {
    let env = with_web();
    let err = env.fail(&["show", "web:nope"]);
    assert!(err.contains("or web: web:nope"), "got: {err}");
}

/// Its default is to rebind the name it was given, which would leave a
/// `web:tree` here that hides the real one.
#[test]
fn ungrafting_another_projects_tree_needs_a_name() {
    let env = with_web();
    let out = env.run_in("web", &["graft", "tree", "a=app/run", "b=app"]);
    assert!(out.status.success());

    let err = env.fail(&["ungraft", "web:tree", "a"]);
    assert!(err.contains("--as"), "unhelpful error: {err}");

    env.ok(&["ungraft", "web:tree", "a", "--as", "smaller"]);
    assert_eq!(env.entry_names("smaller"), ["b"]);
    assert_eq!(env.entry_names("web:tree"), ["a", "b"]);
}
