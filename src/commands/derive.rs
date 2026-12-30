use anyhow::{anyhow, bail, Result};

use crate::model::Object;
use crate::names::{check_binding_name, check_entry_name};
use crate::resolve::{load_tree, resolve};
use crate::storage::{Binding, Db, Workspace};

const DEFAULT_NAMESPACE: &str = "manual:default";

/// Edits a tree's shape as data. The source can be a captured directory
/// or a composed object; the result is always a new Composed object,
/// since it was built in the store rather than captured from disk. The
/// source is never touched.
///
/// Transforms apply in a fixed order — all drops, then all renames, then
/// all replaces — regardless of how the flags were ordered on the command
/// line. Each stage sees the result of the one before it.
pub fn run(
    source: String,
    as_name: String,
    drops: Vec<String>,
    renames: Vec<String>,
    replaces: Vec<String>,
    namespace: Option<String>,
) -> Result<()> {
    if drops.is_empty() && renames.is_empty() && replaces.is_empty() {
        bail!("derive needs at least one of --drop, --rename, --replace");
    }
    check_binding_name(&as_name)?;
    let ws = Workspace::find(None)?;
    let db = Db::open(&ws.store.db_path())?;
    let namespace_id = namespace.unwrap_or_else(|| DEFAULT_NAMESPACE.to_string());

    let (source_id, _) = resolve(&db, &namespace_id, &source)?;
    let mut entries = load_tree(&db, &source_id, &source)?;

    for name in &drops {
        if entries.remove(name).is_none() {
            bail!("no such entry '{name}' in {source}");
        }
    }

    for raw in &renames {
        let (old, new) = raw
            .split_once('=')
            .ok_or_else(|| anyhow!("expected old=new, got: {raw}"))?;
        check_entry_name(new)?;
        let id = entries
            .remove(old)
            .ok_or_else(|| anyhow!("no such entry '{old}' in {source}"))?;
        if entries.contains_key(new) {
            bail!("cannot rename '{old}' to '{new}': an entry named '{new}' already exists");
        }
        entries.insert(new.to_string(), id);
    }

    for raw in &replaces {
        let (name, replacement) = raw
            .split_once('=')
            .ok_or_else(|| anyhow!("expected entry=source, got: {raw}"))?;
        if !entries.contains_key(name) {
            bail!("no such entry '{name}' in {source}");
        }
        let (replacement_id, _) = resolve(&db, &namespace_id, replacement)?;
        entries.insert(name.to_string(), replacement_id);
    }

    let obj = Object::new_composed(entries);
    db.put_object(&obj)?;
    db.bind(&Binding {
        namespace_id,
        name: as_name.clone(),
        object_id: obj.id.clone(),
        original_path: None,
        mode: None,
        mtime: None,
    })?;

    println!("Derived {as_name} from {source} ({})", obj.id.as_str());
    Ok(())
}
