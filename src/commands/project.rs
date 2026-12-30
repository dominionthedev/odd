use anyhow::{anyhow, bail, Result};
use std::collections::BTreeMap;

use crate::model::Object;
use crate::names::check_binding_name;
use crate::resolve::{load_tree, resolve};
use crate::storage::{Binding, Db, Workspace};

const DEFAULT_NAMESPACE: &str = "manual:default";

/// Keeps only the named top-level entries of a tree, same names and same
/// children, as a new Composed object. It's an allowlist: `derive --drop`
/// says what to remove, this says what to keep. Reaching below the top
/// level is `splice`'s job.
pub fn run(
    source: String,
    include: Vec<String>,
    as_name: String,
    namespace: Option<String>,
) -> Result<()> {
    if include.is_empty() {
        bail!("project needs at least one --include entry");
    }
    check_binding_name(&as_name)?;
    let ws = Workspace::find(None)?;
    let db = Db::open(&ws.store.db_path())?;
    let namespace_id = namespace.unwrap_or_else(|| DEFAULT_NAMESPACE.to_string());

    let (source_id, _) = resolve(&db, &namespace_id, &source)?;
    let all = load_tree(&db, &source_id, &source)?;

    let mut kept = BTreeMap::new();
    for name in &include {
        let id = all
            .get(name)
            .ok_or_else(|| anyhow!("no such entry '{name}' in {source}"))?;
        kept.insert(name.clone(), id.clone());
    }

    let obj = Object::new_composed(kept);
    db.put_object(&obj)?;
    db.bind(&Binding {
        namespace_id,
        name: as_name.clone(),
        object_id: obj.id.clone(),
        original_path: None,
        mode: None,
        mtime: None,
    })?;

    println!("Projected {as_name} from {source} ({})", obj.id.as_str());
    Ok(())
}
