mod common;
use common::Env;

fn two_entry_bundle(env: &Env) {
    env.write("a.txt", b"a");
    env.write("b.txt", b"b");
    env.ok(&["remember", "a.txt"]);
    env.ok(&["remember", "b.txt"]);
    env.ok(&["graft", "bundle", "A=a.txt", "B=b.txt"]);
}

#[test]
fn drop_removes_an_entry_and_leaves_the_source_alone() {
    let env = Env::new();
    two_entry_bundle(&env);
    let before = env.entries("bundle");

    env.ok(&["derive", "bundle", "--as", "slim", "--drop", "B"]);

    assert_eq!(env.entry_names("slim"), vec!["A"]);
    assert_eq!(env.entries("bundle"), before, "source must be untouched");
}

#[test]
fn rename_moves_the_child_to_a_new_name() {
    let env = Env::new();
    two_entry_bundle(&env);
    let b_id = env
        .entries("bundle")
        .into_iter()
        .find(|(n, _)| n == "B")
        .unwrap()
        .1;

    env.ok(&["derive", "bundle", "--as", "renamed", "--rename", "B=C"]);

    let entries = env.entries("renamed");
    assert_eq!(
        entries.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
        vec!["A", "C"]
    );
    let c_id = &entries.iter().find(|(n, _)| n == "C").unwrap().1;
    assert_eq!(c_id, &b_id, "rename must keep pointing at the same child");
}

#[test]
fn replace_points_an_existing_entry_at_a_different_source() {
    let env = Env::new();
    two_entry_bundle(&env);
    env.write("c.txt", b"c");
    env.ok(&["remember", "c.txt"]);
    let c_id = env
        .ok(&["show", "c.txt"])
        .lines()
        .find_map(|l| l.strip_prefix("id:      ").map(str::to_string))
        .unwrap();

    env.ok(&[
        "derive",
        "bundle",
        "--as",
        "swapped",
        "--replace",
        "B=c.txt",
    ]);

    let entries = env.entries("swapped");
    assert_eq!(entries.iter().find(|(n, _)| n == "B").unwrap().1, c_id);
}

#[test]
fn a_captured_directory_can_be_the_source_and_the_result_is_composed() {
    let env = Env::new();
    env.write("app/keep.txt", b"k");
    env.write("app/secret.txt", b"s");
    env.ok(&["remember", "app", "-r"]);

    env.ok(&["derive", "app", "--as", "app-clean", "--drop", "secret.txt"]);

    assert_eq!(env.entry_names("app-clean"), vec!["keep.txt"]);
    assert!(env.ok(&["show", "app-clean"]).contains("Composed"));
    assert_eq!(
        env.entry_names("app"),
        vec!["keep.txt", "secret.txt"],
        "the captured directory must be untouched"
    );
}

#[test]
fn flags_combine_in_one_call() {
    let env = Env::new();
    two_entry_bundle(&env);
    env.ok(&[
        "derive", "bundle", "--as", "both", "--drop", "A", "--rename", "B=Z",
    ]);
    assert_eq!(env.entry_names("both"), vec!["Z"]);
}

#[test]
fn needs_at_least_one_transform() {
    let env = Env::new();
    two_entry_bundle(&env);
    let err = env.fail(&["derive", "bundle", "--as", "noop"]);
    assert!(err.contains("at least one"), "got: {err}");
}

#[test]
fn dropping_a_missing_entry_fails() {
    let env = Env::new();
    two_entry_bundle(&env);
    let err = env.fail(&["derive", "bundle", "--as", "x", "--drop", "nope"]);
    assert!(err.contains("no such entry"), "got: {err}");
}

#[test]
fn renaming_onto_an_existing_entry_fails() {
    let env = Env::new();
    two_entry_bundle(&env);
    let err = env.fail(&["derive", "bundle", "--as", "x", "--rename", "A=B"]);
    assert!(err.contains("already exists"), "got: {err}");
}

#[test]
fn replacing_an_entry_that_does_not_exist_fails() {
    let env = Env::new();
    two_entry_bundle(&env);
    let err = env.fail(&["derive", "bundle", "--as", "x", "--replace", "nope=a.txt"]);
    assert!(err.contains("no such entry"), "got: {err}");
}

#[test]
fn a_plain_file_is_not_a_valid_source() {
    let env = Env::new();
    env.write("a.txt", b"a");
    env.ok(&["remember", "a.txt"]);
    let err = env.fail(&["derive", "a.txt", "--as", "x", "--drop", "y"]);
    assert!(err.contains("not a directory or composed"), "got: {err}");
}
