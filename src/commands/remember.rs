use anyhow::{anyhow, bail, Context, Result};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::model::{Entry, Object};
use crate::names::check_binding_name;
use crate::storage::{Binding, BlobStore, Db, Workspace};

pub fn run(
    path: PathBuf,
    as_name: Option<String>,
    namespace: Option<String>,
    recursive: bool,
) -> Result<()> {
    let ws = Workspace::find(None)?;
    let db = Db::open(&ws.store.db_path())?;
    let blobs = BlobStore::new(ws.store.objects_dir());
    let namespace_id = ws.namespace_or(namespace)?;

    if !path.is_dir() && !path.is_file() {
        bail!("not a file or directory: {}", path.display());
    }
    let source = absolute(&path)?;
    let name = match as_name {
        Some(name) => name,
        None => utf8(source.file_name().map_or(source.as_path(), Path::new))?.to_string(),
    };
    check_binding_name(&name).context("choose a name with --as")?;

    if source.is_dir() {
        if !recursive {
            bail!(
                "{} is a directory; pass -r/--recursive to remember it",
                path.display()
            );
        }
        let entry = remember_dir(&db, &blobs, &namespace_id, &name, &source)?;
        println!(
            "Remembered {} as {} ({})",
            path.display(),
            name,
            entry.id.as_str()
        );
    } else {
        let entry = remember_file(&db, &blobs, &namespace_id, &name, &source)?;
        println!(
            "Remembered {} as {} ({})",
            path.display(),
            name,
            entry.id.as_str()
        );
    }

    Ok(())
}

/// A binding outlives the shell that made it, so its original path can't
/// depend on the directory `remember` happened to run in. Only the parent
/// is canonicalized: a symlink named explicitly keeps its own location
/// instead of being recorded as its target's.
fn absolute(path: &Path) -> Result<PathBuf> {
    let resolve = |p: &Path| {
        p.canonicalize()
            .with_context(|| format!("resolve {}", p.display()))
    };
    match path.file_name() {
        Some(name) => {
            let parent = path.parent().filter(|p| !p.as_os_str().is_empty());
            Ok(resolve(parent.unwrap_or(Path::new(".")))?.join(name))
        }
        // `.` and `..` have no name of their own until resolved.
        None => resolve(path),
    }
}

/// Names and paths are stored as text. A lossy conversion can map two
/// files to one name and drop the first, so refuse rather than lose one.
fn utf8(path: &Path) -> Result<&str> {
    path.to_str()
        .ok_or_else(|| anyhow!("name is not valid UTF-8: {}", path.display()))
}

fn stat_binding_fields(path: &Path) -> Result<(Option<u32>, Option<i64>)> {
    let meta = fs::metadata(path).with_context(|| format!("stat {}", path.display()))?;
    #[cfg(unix)]
    let mode = {
        use std::os::unix::fs::PermissionsExt;
        Some(meta.permissions().mode())
    };
    #[cfg(not(unix))]
    let mode: Option<u32> = None;

    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64);

    Ok((mode, mtime))
}

/// Capture one file as a blob, bind `name` to it. Path-specific facts go
/// on the binding, never on the object — see model::Object's own docs.
fn remember_file(
    db: &Db,
    blobs: &BlobStore,
    namespace_id: &str,
    name: &str,
    path: &Path,
) -> Result<Entry> {
    let (hash, data) = crate::storage::hash_file(path)?;
    blobs.put_bytes(&data)?;
    let obj = Object::new_file(hash);
    db.put_object(&obj)?;

    let (mode, mtime) = stat_binding_fields(path)?;
    let binding = Binding {
        namespace_id: namespace_id.to_string(),
        name: name.to_string(),
        object_id: obj.id.clone(),
        original_path: Some(utf8(path)?.to_string()),
        mode,
        mtime,
    };
    db.bind(&binding)?;

    Ok(Entry {
        executable: binding.is_executable(),
        id: obj.id,
    })
}

/// Capture a directory recursively. Each child (file or subdirectory) is
/// bound in its own right under `<name>/<child>`, in addition to the
/// directory itself being bound under `name` — so any nested file can be
/// `show`n or `resurrect`ed on its own later, not only as part of the
/// whole tree.
///
/// Directory entries are built from what's actually on disk right now,
/// not from prior bindings — a directory object's structural id has to
/// reflect its real current children.
fn remember_dir(
    db: &Db,
    blobs: &BlobStore,
    namespace_id: &str,
    name: &str,
    path: &Path,
) -> Result<Entry> {
    let mut dir_entries: Vec<_> = fs::read_dir(path)
        .with_context(|| format!("read dir {}", path.display()))?
        .collect::<std::io::Result<Vec<_>>>()
        .with_context(|| format!("read dir entries {}", path.display()))?;
    dir_entries.sort_by_key(|e| e.file_name());

    let mut entries: BTreeMap<String, Entry> = BTreeMap::new();
    for entry in dir_entries {
        let child_path = entry.path();
        let file_name = utf8(Path::new(&entry.file_name()))?.to_string();
        let child_name = format!("{name}/{file_name}");

        // `file_type` doesn't follow links, unlike `Path::is_dir`/`is_file`.
        let file_type = entry
            .file_type()
            .with_context(|| format!("stat {}", child_path.display()))?;
        // The locator is Odd's own state. Captured, it would come back on
        // `resurrect` and could rebind a workspace to another store.
        if file_type.is_dir() && entry.file_name() == ".odd" {
            continue;
        }
        let child = if file_type.is_dir() {
            remember_dir(db, blobs, namespace_id, &child_name, &child_path)?
        } else if file_type.is_file() {
            remember_file(db, blobs, namespace_id, &child_name, &child_path)?
        } else {
            // Symlinks and other special files are out of scope for this
            // slice — skip rather than guess at semantics for them.
            continue;
        };
        entries.insert(file_name, child);
    }

    let obj = Object::new_directory(entries);
    db.put_object(&obj)?;

    let (mode, mtime) = stat_binding_fields(path)?;
    let binding = Binding {
        namespace_id: namespace_id.to_string(),
        name: name.to_string(),
        object_id: obj.id.clone(),
        original_path: Some(utf8(path)?.to_string()),
        mode,
        mtime,
    };
    db.bind(&binding)?;

    Ok(Entry {
        executable: false,
        id: obj.id,
    })
}
