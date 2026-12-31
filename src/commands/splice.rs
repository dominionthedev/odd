use anyhow::{anyhow, bail, Result};

use crate::names::check_binding_name;
use crate::resolve::{load_tree, resolve};
use crate::storage::{Binding, Db, Workspace};

/// Pulls a nested entry out of a tree as its own named object. Nothing
/// new is built: a child already is a content-addressed object, so the
/// new name simply points at it. That's also why the result has the same
/// id as the child had inside the tree.
pub fn run(
    source: String,
    entry_path: String,
    as_name: String,
    namespace: Option<String>,
) -> Result<()> {
    let segments: Vec<&str> = entry_path.split('/').collect();
    if segments.iter().any(|s| s.is_empty()) {
        bail!("invalid entry path '{entry_path}': empty segment");
    }

    check_binding_name(&as_name)?;
    let ws = Workspace::find(None)?;
    let db = Db::open(&ws.store.db_path())?;
    let namespace_id = ws.namespace_or(namespace)?;

    let (mut current_id, _) = resolve(&db, &namespace_id, &source)?;
    let mut executable = false;
    let mut walked = source.clone();
    for segment in segments {
        let entries = load_tree(&db, &current_id, &walked)?;
        let entry = entries
            .get(segment)
            .ok_or_else(|| anyhow!("no such entry '{segment}' in {walked}"))?;
        current_id = entry.id.clone();
        executable = entry.executable;
        walked = format!("{walked}/{segment}");
    }

    db.bind(&Binding {
        namespace_id,
        name: as_name.clone(),
        object_id: current_id.clone(),
        original_path: None,
        // The tree only knew "executable"; this is the usual mode for that.
        mode: executable.then_some(0o755),
        mtime: None,
    })?;

    println!(
        "Spliced {entry_path} from {source} as {as_name} ({})",
        current_id.as_str()
    );
    Ok(())
}
