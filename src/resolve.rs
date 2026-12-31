use anyhow::{anyhow, bail, Result};
use std::collections::BTreeMap;

use crate::model::{ContentRef, Entry, ObjectId, ObjectKind};
use crate::storage::{Binding, Db};

/// The one place a target string turns into an object id. Exact-length
/// rule only (see ObjectId::looks_like_id) — never a threshold guess.
/// Returns the binding too when resolution went through a name, since
/// some callers (resurrect) need the binding's own recorded facts, not
/// just the id it points at.
///
/// A name is looked up in `namespace_id` first. Only if it isn't there does
/// `project:name` mean another project's binding, so a file that happens to
/// have a colon in its name is never shadowed.
pub fn resolve(db: &Db, namespace_id: &str, target: &str) -> Result<(ObjectId, Option<Binding>)> {
    if ObjectId::looks_like_id(target) {
        Ok((ObjectId(target.to_string()), None))
    } else if let Some(binding) = db.lookup_binding(namespace_id, target)? {
        let id = binding.object_id.clone();
        Ok((id, Some(binding)))
    } else if let Some((other, name)) = target.split_once(':') {
        let binding = db
            .lookup_binding(other, name)?
            .ok_or_else(|| anyhow!("not remembered in {namespace_id} or {other}: {target}"))?;
        Ok((binding.object_id.clone(), Some(binding)))
    } else {
        bail!("not remembered in {namespace_id}: {target}")
    }
}

/// Resolves something about to be placed in a tree. A file named through a
/// binding brings its executable bit along; a raw id has none to bring.
pub fn resolve_entry(db: &Db, namespace_id: &str, target: &str) -> Result<Entry> {
    let (id, binding) = resolve(db, namespace_id, target)?;
    let obj = db
        .get_object(&id)?
        .ok_or_else(|| anyhow!("no such object: {}", id.as_str()))?;
    // Directories have the same mode bit, but there it means "searchable".
    let executable = obj.kind == ObjectKind::File && binding.is_some_and(|b| b.is_executable());
    Ok(Entry { id, executable })
}

/// Loads the entry map of a tree-shaped object — a captured Directory or
/// a Composed one, which share content shape on purpose. `label` is what
/// the user called it, used only for error messages.
pub fn load_tree(db: &Db, id: &ObjectId, label: &str) -> Result<BTreeMap<String, Entry>> {
    let obj = db
        .get_object(id)?
        .ok_or_else(|| anyhow!("object referenced but missing: {}", id.as_str()))?;
    match obj.content {
        ContentRef::Directory { entries } => Ok(entries),
        ContentRef::Blob { .. } => bail!("{label} is a file, not a directory or composed object"),
    }
}
