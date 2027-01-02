use anyhow::{anyhow, bail, Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

use crate::names::check_namespace;
use crate::storage::Db;

fn odd_home() -> Result<PathBuf> {
    if let Ok(p) = std::env::var("ODD_HOME") {
        return Ok(PathBuf::from(p));
    }
    let base = dirs_next_data_dir()?;
    Ok(base.join("odd"))
}

// Minimal stand-in for a dirs crate — kept in-house since this is the only
// thing we need it for right now. Revisit if a second use case shows up.
fn dirs_next_data_dir() -> Result<PathBuf> {
    let home = std::env::var("HOME").context("HOME not set")?;
    Ok(PathBuf::from(home).join(".local").join("share"))
}

fn slugify(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

/// Owner-only: blobs carry none of the permissions their originals had, so
/// a private key would otherwise be readable by anyone who can reach it.
fn create_private_dir(path: &Path) -> Result<()> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder
        .recursive(true)
        .create(path)
        .with_context(|| format!("create {}", path.display()))
}

/// The one store every project shares. Projects are namespaces inside it,
/// which is what lets one project use another's files.
pub struct Store {
    path: PathBuf,
}

impl Store {
    fn open() -> Result<Self> {
        let path = odd_home()?;
        create_private_dir(&path.join("objects"))?;
        Ok(Self { path })
    }

    pub fn db_path(&self) -> PathBuf {
        self.path.join("metadata.db")
    }

    pub fn objects_dir(&self) -> PathBuf {
        self.path.join("objects")
    }
}

pub struct Workspace {
    pub odd_dir: PathBuf,
    /// The project's own namespace, used unless a command is given `--ns`.
    pub namespace: String,
    pub store: Store,
}

impl Workspace {
    /// Without an explicit namespace, takes a slug of the directory name,
    /// but only if nothing uses it yet. Two unrelated projects can easily
    /// share a directory name, and sharing a namespace by accident lets
    /// each overwrite the other's bindings.
    pub fn init(at: &Path, namespace: Option<String>) -> Result<Self> {
        let odd_dir = at.join(".odd");
        if odd_dir.exists() {
            bail!(".odd already exists at {}", at.display());
        }
        let explicit = namespace.is_some();
        let namespace = match namespace {
            Some(namespace) => namespace,
            None => at
                .file_name()
                .map(|n| slugify(&n.to_string_lossy()))
                .filter(|slug| !slug.is_empty())
                .ok_or_else(|| {
                    anyhow!("can't make a namespace from this directory's name; pass --ns <name>")
                })?,
        };
        check_namespace(&namespace)?;

        let store = Store::open()?;
        let db = Db::open(&store.db_path())?;
        if !explicit && db.namespace_exists(&namespace)? {
            bail!(
                "a project named '{namespace}' already exists; pass --ns {namespace} if this \
                 is the same project, or --ns <other-name> for a new one"
            );
        }
        fs::create_dir_all(&odd_dir).context("create .odd")?;
        fs::write(odd_dir.join("namespace"), &namespace).context("write namespace locator")?;
        db.add_namespace(&namespace)?;
        Ok(Self {
            odd_dir,
            namespace,
            store,
        })
    }

    pub fn find(start: Option<PathBuf>) -> Result<Self> {
        let mut dir = start.unwrap_or(std::env::current_dir()?);
        loop {
            let candidate = dir.join(".odd");
            if candidate.is_dir() {
                let namespace = fs::read_to_string(candidate.join("namespace"))
                    .with_context(|| {
                        format!(
                            "{} has no namespace; delete it and run `odd init` again",
                            candidate.display()
                        )
                    })?
                    .trim()
                    .to_string();
                check_namespace(&namespace)?;
                return Ok(Self {
                    odd_dir: candidate,
                    namespace,
                    store: Store::open()?,
                });
            }
            if !dir.pop() {
                bail!("not inside an odd workspace (no .odd found)");
            }
        }
    }

    /// The namespace a command works in: `--ns` if given, else the project's.
    pub fn namespace_or(&self, explicit: Option<String>) -> Result<String> {
        match explicit {
            Some(namespace) => {
                check_namespace(&namespace)?;
                Ok(namespace)
            }
            None => Ok(self.namespace.clone()),
        }
    }
}
