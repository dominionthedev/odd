mod common;
use common::Env;

fn id_of(env: &Env, target: &str) -> String {
    env.ok(&["show", target])
        .lines()
        .find_map(|l| l.strip_prefix("id:      ").map(str::to_string))
        .unwrap()
}

fn nested_app(env: &Env) {
    env.write("app/README.md", b"readme");
    env.write("app/src/main.rs", b"fn main() {}");
    env.write("app/src/lib.rs", b"// lib");
    env.ok(&["remember", "app", "-r"]);
}

#[test]
fn splicing_a_file_reuses_its_existing_object() {
    let env = Env::new();
    nested_app(&env);

    env.ok(&["splice", "app", "src/main.rs", "--as", "main"]);

    assert_eq!(id_of(&env, "main"), id_of(&env, "app/src/main.rs"));
}

#[test]
fn splicing_a_subdirectory_gives_a_standalone_tree_that_resurrects() {
    let env = Env::new();
    nested_app(&env);

    env.ok(&["splice", "app", "src", "--as", "just-src"]);
    assert_eq!(env.entry_names("just-src"), vec!["lib.rs", "main.rs"]);

    env.ok(&["resurrect", "just-src", "--dest", "out"]);
    assert_eq!(
        std::fs::read(env.path("out/main.rs")).unwrap(),
        b"fn main() {}"
    );
    assert_eq!(std::fs::read(env.path("out/lib.rs")).unwrap(), b"// lib");
}

#[test]
fn works_on_a_composed_source_too() {
    let env = Env::new();
    nested_app(&env);
    env.ok(&["graft", "bundle", "code=app/src", "docs=app/README.md"]);

    env.ok(&["splice", "bundle", "code/main.rs", "--as", "m"]);

    assert_eq!(id_of(&env, "m"), id_of(&env, "app/src/main.rs"));
}

#[test]
fn the_source_is_left_alone() {
    let env = Env::new();
    nested_app(&env);
    let before = env.entries("app");
    env.ok(&["splice", "app", "src", "--as", "s"]);
    assert_eq!(env.entries("app"), before);
}

#[test]
fn a_missing_entry_fails_and_names_where_it_looked() {
    let env = Env::new();
    nested_app(&env);
    let err = env.fail(&["splice", "app", "src/nope.rs", "--as", "x"]);
    assert!(
        err.contains("no such entry 'nope.rs' in app/src"),
        "got: {err}"
    );
}

#[test]
fn walking_through_a_file_fails() {
    let env = Env::new();
    nested_app(&env);
    let err = env.fail(&["splice", "app", "README.md/deeper", "--as", "x"]);
    assert!(err.contains("not a directory or composed"), "got: {err}");
}

#[test]
fn empty_path_segments_are_rejected() {
    let env = Env::new();
    nested_app(&env);
    let err = env.fail(&["splice", "app", "src//main.rs", "--as", "x"]);
    assert!(err.contains("empty segment"), "got: {err}");
}
