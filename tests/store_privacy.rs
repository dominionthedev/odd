mod common;

use common::Env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

fn find(dir: &Path, name: &str) -> Option<PathBuf> {
    fs::read_dir(dir).unwrap().find_map(|entry| {
        let path = entry.unwrap().path();
        if path.file_name().unwrap() == name {
            Some(path)
        } else if path.is_dir() {
            find(&path, name)
        } else {
            None
        }
    })
}

/// A 0600 key used to be copied into the store as a 0644 blob anyone on
/// the machine could read.
#[test]
fn only_the_owner_can_read_the_store() {
    let env = Env::new();
    env.write("id_ed25519", b"secret");
    env.ok(&["remember", "id_ed25519"]);

    for (name, expected) in [("objects", 0o700), ("metadata.db", 0o600)] {
        let path = find(&env.odd_home(), name).unwrap();
        let mode = fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, expected, "{name} is {mode:o}");
    }
}
