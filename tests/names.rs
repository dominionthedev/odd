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
