mod common;
use common::Env;

fn app(env: &Env) {
    env.write("app/README.md", b"readme");
    env.write("app/LICENSE", b"mit");
    env.write("app/src/main.rs", b"fn main() {}");
    env.ok(&["remember", "app", "-r"]);
}

#[test]
fn keeps_only_the_included_entries_with_their_original_children() {
    let env = Env::new();
    app(&env);
    let all = env.entries("app");

    env.ok(&[
        "project",
        "app",
        "--include",
        "README.md,src",
        "--as",
        "slice",
    ]);

    let kept = env.entries("slice");
    assert_eq!(
        kept.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
        vec!["README.md", "src"]
    );
    for (name, id) in &kept {
        assert_eq!(
            &all.iter().find(|(n, _)| n == name).unwrap().1,
            id,
            "{name} must still point at the same child"
        );
    }
}

#[test]
fn the_include_flag_can_be_repeated_instead_of_comma_separated() {
    let env = Env::new();
    app(&env);
    env.ok(&[
        "project",
        "app",
        "--include",
        "README.md",
        "--include",
        "LICENSE",
        "--as",
        "s",
    ]);
    assert_eq!(env.entry_names("s"), vec!["LICENSE", "README.md"]);
}

#[test]
fn the_source_is_left_alone_and_the_result_is_composed() {
    let env = Env::new();
    app(&env);
    let before = env.entries("app");
    env.ok(&["project", "app", "--include", "LICENSE", "--as", "s"]);
    assert_eq!(env.entries("app"), before);
    assert!(env.ok(&["show", "s"]).contains("Composed"));
}

#[test]
fn a_projection_resurrects_as_only_the_kept_files() {
    let env = Env::new();
    app(&env);
    env.ok(&["project", "app", "--include", "LICENSE", "--as", "s"]);
    env.ok(&["resurrect", "s", "--dest", "out"]);
    assert!(env.path("out/LICENSE").is_file());
    assert!(!env.path("out/README.md").exists());
    assert!(!env.path("out/src").exists());
}

#[test]
fn including_a_missing_entry_fails() {
    let env = Env::new();
    app(&env);
    let err = env.fail(&["project", "app", "--include", "nope", "--as", "s"]);
    assert!(err.contains("no such entry 'nope' in app"), "got: {err}");
}

#[test]
fn include_is_required() {
    let env = Env::new();
    app(&env);
    let err = env.fail(&["project", "app", "--as", "s"]);
    assert!(err.contains("--include"), "got: {err}");
}

#[test]
fn a_plain_file_is_not_a_valid_source() {
    let env = Env::new();
    env.write("a.txt", b"a");
    env.ok(&["remember", "a.txt"]);
    let err = env.fail(&["project", "a.txt", "--include", "x", "--as", "s"]);
    assert!(err.contains("not a directory or composed"), "got: {err}");
}
