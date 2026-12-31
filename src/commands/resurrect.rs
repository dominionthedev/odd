use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};

use crate::model::{ContentRef, Object, ObjectId};
use crate::names::check_entry_name;
use crate::resolve::resolve;
use crate::storage::{BlobStore, Db, Workspace};

pub fn run(
    target: String,
    dest: Option<PathBuf>,
    force: bool,
    namespace: Option<String>,
) -> Result<()> {
    let ws = Workspace::find(None)?;
    let db = Db::open(&ws.store.db_path())?;
    let blobs = BlobStore::new(ws.store.objects_dir());
    let namespace_id = ws.namespace_or(namespace)?;

    // Default destination comes from the *binding*, per OPERATIONS.md §1 —
    // never from the object, since a deduped object may be reachable from
    // several bindings with different original paths.
    let (object_id, binding) = resolve(&db, &namespace_id, &target)?;
    // The binding may belong to another project; so do its children's.
    let (namespace_id, name) = match &binding {
        Some(b) => (b.namespace_id.clone(), Some(b.name.clone())),
        None => (namespace_id, None),
    };
    let default_dest = binding.and_then(|b| b.original_path).map(PathBuf::from);

    let dest = dest
        .or(default_dest)
        .ok_or_else(|| anyhow::anyhow!("no destination known for {target}; pass --dest"))?;

    let obj = db
        .get_object(&object_id)?
        .ok_or_else(|| anyhow::anyhow!("object referenced but missing: {}", object_id.as_str()))?;

    let source = Source {
        db: &db,
        blobs: &blobs,
        namespace_id: &namespace_id,
    };
    materialize(&source, &obj, name.as_deref(), &dest, force)?;

    println!("Resurrected {} to {}", object_id.as_str(), dest.display());
    Ok(())
}

struct Source<'a> {
    db: &'a Db,
    blobs: &'a BlobStore,
    namespace_id: &'a str,
}

impl Source<'_> {
    /// The mode recorded for `name`, provided it still points at this
    /// object. A tree's children are bound as `<tree>/<child>`; those
    /// bindings can be newer than the tree, or be missing entirely for a
    /// composed one, and then there is no recorded mode to restore.
    fn mode(&self, name: Option<&str>, id: &ObjectId) -> Result<Option<u32>> {
        let Some(name) = name else { return Ok(None) };
        let binding = self.db.lookup_binding(self.namespace_id, name)?;
        Ok(binding.filter(|b| b.object_id == *id).and_then(|b| b.mode))
    }
}

/// Blob content is gated by `force` like any single-file write. Directory
/// content is always allowed to descend into an existing directory —
/// composing into a place that already exists is fine; overwriting an
/// unrelated file there is what `force` actually guards against, and that
/// check happens per-file at the leaves, not once at the top.
fn materialize(
    source: &Source,
    obj: &Object,
    name: Option<&str>,
    dest: &Path,
    force: bool,
) -> Result<()> {
    let mode = source.mode(name, &obj.id)?;
    match &obj.content {
        ContentRef::Blob { hash } => {
            if dest.exists() && !force {
                bail!("destination exists: {} (use --force)", dest.display());
            }
            let data = source.blobs.get_bytes(hash)?;
            if let Some(parent) = dest.parent() {
                fs_create_dir_all(parent)?;
            }
            std::fs::write(dest, data).context("write resurrected file")?;
            set_mode(dest, mode)?;
        }
        ContentRef::Directory { entries } => {
            if dest.exists() && !dest.is_dir() {
                bail!(
                    "destination exists and is not a directory: {}",
                    dest.display()
                );
            }
            let existed = dest.exists();
            fs_create_dir_all(dest)?;
            for (entry, child_id) in entries {
                // Checked here too: a store may hold trees built before
                // entry names were validated.
                check_entry_name(entry)?;
                let child_obj = source.db.get_object(child_id)?.ok_or_else(|| {
                    anyhow::anyhow!("object referenced but missing: {}", child_id.as_str())
                })?;
                let child_name = name.map(|n| format!("{n}/{entry}"));
                materialize(
                    source,
                    &child_obj,
                    child_name.as_deref(),
                    &dest.join(entry),
                    force,
                )?;
            }
            // After the children, since the mode may forbid writing. A
            // directory that was already there keeps its own.
            if !existed {
                set_mode(dest, mode)?;
            }
        }
    }
    Ok(())
}

fn set_mode(path: &Path, mode: Option<u32>) -> Result<()> {
    #[cfg(unix)]
    if let Some(mode) = mode {
        use std::os::unix::fs::PermissionsExt;
        // `mode` is the raw st_mode; the high bits are the file type.
        let permissions = std::fs::Permissions::from_mode(mode & 0o7777);
        std::fs::set_permissions(path, permissions)
            .with_context(|| format!("restore permissions of {}", path.display()))?;
    }
    #[cfg(not(unix))]
    let _ = (path, mode);
    Ok(())
}

fn fs_create_dir_all(path: &Path) -> Result<()> {
    std::fs::create_dir_all(path)
        .with_context(|| format!("create destination directory {}", path.display()))
}
