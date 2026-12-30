//! Names that can be stored but not used safely afterwards.
mod common;

use common::Env;

/// Entry names are joined onto the destination, so `../x` used to write
/// outside it, and an absolute name ignored it altogether.
#[test]
fn entry_names_that_are_not_a_single_file_name_are_refused() {
    let env = Env::new();
    env.write("f.txt", b"hi");
    env.ok(&["remember", "f.txt"]);
    env.ok(&["graft", "g", "ok=f.txt"]);

    for bad in ["../escaped", "/abs", "a/b", "..", "."] {
        let err = env.fail(&["graft", "bad", &format!("{bad}=f.txt")]);
        assert!(err.contains("invalid entry name"), "graft {bad}: {err}");

        let rename = format!("ok={bad}");
        let err = env.fail(&["derive", "g", "--as", "bad", "--rename", &rename]);
        assert!(err.contains("invalid entry name"), "derive {bad}: {err}");
    }
}

/// An id-shaped name always resolves as an id, so binding one succeeded
/// and then nothing could reach it.
#[test]
fn names_that_could_never_be_looked_up_are_refused() {
    let env = Env::new();
    env.write("f.txt", b"hi");
    env.ok(&["remember", "f.txt"]);
    env.ok(&["graft", "g", "a=f.txt", "b=f.txt"]);

    let id = "a".repeat(64);
    for bad in [id.as_str(), ""] {
        env.fail(&["remember", "f.txt", "--as", bad]);
        env.fail(&["graft", bad, "a=f.txt"]);
        env.fail(&["ungraft", "g", "a", "--as", bad]);
        env.fail(&["derive", "g", "--as", bad, "--drop", "a"]);
        env.fail(&["splice", "g", "a", "--as", bad]);
        env.fail(&["project", "g", "--include", "a", "--as", bad]);
    }
}

/// `ungraft` rebinds its target by default, which can't work for an id.
#[test]
fn ungrafting_by_id_needs_a_name_for_the_result() {
    let env = Env::new();
    env.write("f.txt", b"hi");
    env.ok(&["remember", "f.txt"]);
    env.ok(&["graft", "g", "a=f.txt", "b=f.txt"]);
    let show = env.ok(&["show", "g"]);
    let id = show.lines().next().unwrap().split_whitespace().last();
    let id = id.unwrap();

    let err = env.fail(&["ungraft", id, "a"]);
    assert!(err.contains("--as"), "unhelpful error: {err}");

    env.ok(&["ungraft", id, "a", "--as", "smaller"]);
    assert_eq!(env.entry_names("smaller"), ["b"]);
}
