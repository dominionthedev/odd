mod common;

use common::Env;
use std::fs;

fn project(env: &Env, dir: &str) {
    fs::create_dir_all(env.path(dir)).unwrap();
}

#[test]
fn init_names_the_project_after_its_directory() {
    let env = Env::new();
    project(&env, "My App");

    assert!(env.run_in("My App", &["init"]).status.success());

    let locator = fs::read_to_string(env.path("My App/.odd/namespace")).unwrap();
    assert_eq!(locator, "my-app");
    assert!(env.odd_home().join("objects").is_dir());
}

/// Two unrelated projects with the same directory name must not end up
/// overwriting each other's bindings, even before either has any.
#[test]
fn init_joins_an_existing_project_only_when_asked() {
    let env = Env::new();
    project(&env, "a/web");
    project(&env, "b/web");
    assert!(env.run_in("a/web", &["init"]).status.success());

    let refused = env.run_in("b/web", &["init"]);
    assert!(!refused.status.success());
    let stderr = String::from_utf8_lossy(&refused.stderr);
    assert!(stderr.contains("--ns web"), "unhelpful error: {stderr}");
    assert!(!env.path("b/web/.odd").exists());

    env.write("a/web/f.txt", b"hi");
    assert!(env.run_in("a/web", &["remember", "f.txt"]).status.success());
    assert!(env
        .run_in("b/web", &["init", "--ns", "web"])
        .status
        .success());
    assert!(env.run_in("b/web", &["show", "f.txt"]).status.success());
}

/// One store, but a plain name only ever means the current project's.
#[test]
fn projects_do_not_see_each_others_names() {
    let env = Env::new();
    for (dir, text) in [("web", "from web"), ("api", "from api")] {
        project(&env, dir);
        env.write(&format!("{dir}/README"), text.as_bytes());
        assert!(env.run_in(dir, &["init"]).status.success());
        assert!(env.run_in(dir, &["remember", "README"]).status.success());
    }

    let out = env.run_in("web", &["resurrect", "README", "--force"]);
    assert!(out.status.success());
    assert_eq!(fs::read(env.path("web/README")).unwrap(), b"from web");
}

#[test]
fn a_name_used_through_the_ns_flag_counts_as_taken() {
    let env = Env::new();
    env.write("f.txt", b"hi");
    env.ok(&["remember", "f.txt", "--ns", "web"]);
    project(&env, "web");

    assert!(!env.run_in("web", &["init"]).status.success());
}

#[test]
fn namespaces_that_could_not_be_referred_to_are_refused() {
    let env = Env::new();
    project(&env, "p");
    env.write("f.txt", b"hi");
    for bad in ["", " padded ", "a:b", "a/b"] {
        let out = env.run_in("p", &["init", "--ns", bad]);
        assert!(!out.status.success(), "accepted namespace {bad:?}");
        assert!(!env.path("p/.odd").exists());
        env.fail(&["remember", "f.txt", "--ns", bad]);
    }
}
