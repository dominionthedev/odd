// Shared by the integration tests added from `derive` onward. Not every
// test file uses every helper, hence the allow.
#![allow(dead_code)]

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

/// A throwaway ODD_HOME-equivalent plus an initialised project directory.
pub struct Env {
    home: tempfile::TempDir,
    project: tempfile::TempDir,
}

impl Env {
    pub fn new() -> Self {
        let env = Self {
            home: tempfile::tempdir().unwrap(),
            project: tempfile::tempdir().unwrap(),
        };
        env.ok(&["init"]);
        env
    }

    pub fn path(&self, rel: &str) -> PathBuf {
        self.project.path().join(rel)
    }

    /// Where the store lives when ODD_HOME isn't set.
    pub fn odd_home(&self) -> PathBuf {
        self.home.path().join(".local/share/odd")
    }

    pub fn write(&self, rel: &str, bytes: &[u8]) {
        let p = self.path(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(p, bytes).unwrap();
    }

    pub fn run(&self, args: &[&str]) -> Output {
        self.run_in("", args)
    }

    /// Runs the command from a directory inside the project.
    pub fn run_in(&self, rel: &str, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_odd"))
            .args(args)
            .current_dir(self.path(rel))
            .env("HOME", self.home.path())
            .env_remove("ODD_HOME")
            .output()
            .unwrap()
    }

    /// Runs the command, asserts it succeeded, returns stdout.
    pub fn ok(&self, args: &[&str]) -> String {
        let out = self.run(args);
        assert!(
            out.status.success(),
            "odd {args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).to_string()
    }

    /// Runs the command, asserts it failed, returns stderr.
    pub fn fail(&self, args: &[&str]) -> String {
        let out = self.run(args);
        assert!(!out.status.success(), "odd {args:?} unexpectedly succeeded");
        String::from_utf8_lossy(&out.stderr).to_string()
    }

    /// (entry name, child id) pairs from `odd show`, in display order.
    pub fn entries(&self, target: &str) -> Vec<(String, String)> {
        self.ok(&["show", target])
            .lines()
            .filter_map(|l| {
                let l = l.strip_prefix("  ")?;
                let (name, id) = l.split_once(" -> ")?;
                let id = id.split(' ').next()?;
                Some((name.to_string(), id.to_string()))
            })
            .collect()
    }

    pub fn entry_names(&self, target: &str) -> Vec<String> {
        self.entries(target).into_iter().map(|(n, _)| n).collect()
    }
}
