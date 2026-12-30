mod common;

use common::Env;
use std::process::Command;

/// Fails without the fix it covers: before the default-slug change, an
/// `init` with no --store produced a raw UUID directory name. This checks
/// that a workspace and a readable, non-UUID store both actually exist
/// on disk after `odd init`.
#[test]
fn init_creates_workspace_and_readable_store_name() {
    let odd_home = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();

    let status = Command::new(env!("CARGO_BIN_EXE_odd"))
        .arg("init")
        .current_dir(project.path())
        .env("HOME", odd_home.path())
        .env_remove("ODD_HOME")
        .status()
        .expect("run odd init");
    assert!(status.success());

    let odd_dir = project.path().join(".odd");
    assert!(odd_dir.is_dir(), ".odd was not created");

    let store_id = std::fs::read_to_string(odd_dir.join("store_id"))
        .expect("store_id locator missing")
        .trim()
        .to_string();

    // The store id should be a slug of the project dir name, not a raw
    // UUID — a UUID always contains hyphens in the 8-4-4-4-12 shape.
    assert!(
        !store_id.contains('-') || store_id.len() != 36,
        "expected a readable slug, got what looks like a raw UUID: {store_id}"
    );

    let store_dir = odd_home
        .path()
        .join(".local")
        .join("share")
        .join("odd")
        .join("stores")
        .join(&store_id);
    assert!(
        store_dir.join("objects").is_dir(),
        "store objects/ dir missing"
    );
}

/// Two unrelated projects with the same directory name used to end up in
/// one store, where remembering a file in one replaced the other's.
#[test]
fn init_attaches_to_an_existing_store_only_when_asked() {
    let env = Env::new();
    for dir in ["a/web", "b/web"] {
        std::fs::create_dir_all(env.path(dir)).unwrap();
    }
    assert!(env.run_in("a/web", &["init"]).status.success());

    let refused = env.run_in("b/web", &["init"]);
    assert!(!refused.status.success());
    let stderr = String::from_utf8_lossy(&refused.stderr);
    assert!(stderr.contains("--store web"), "unhelpful error: {stderr}");
    assert!(!env.path("b/web/.odd").exists());

    let attached = env.run_in("b/web", &["init", "--store", "web"]);
    assert!(attached.status.success());
}

/// A store id is joined onto the stores directory, so it has to stay one
/// component, whether typed or read from a locator.
#[test]
fn store_names_that_leave_the_stores_directory_are_refused() {
    let env = Env::new();
    std::fs::create_dir(env.path("p")).unwrap();
    let absolute = env.path("elsewhere").display().to_string();
    for bad in ["", "..", "../escaped", "a/b", " padded ", &absolute] {
        let out = env.run_in("p", &["init", "--store", bad]);
        assert!(!out.status.success(), "accepted store name {bad:?}");
        assert!(!env.path("p/.odd").exists());
    }

    env.write(".odd/store_id", b"../stores");
    let err = env.fail(&["show", "x"]);
    assert!(err.contains("invalid store name"), "got: {err}");
}
