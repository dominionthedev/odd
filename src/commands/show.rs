use anyhow::Result;

use crate::model::ContentRef;
use crate::resolve::resolve;
use crate::storage::{Db, Workspace};

pub fn run(target: String, namespace: Option<String>) -> Result<()> {
    let ws = Workspace::find(None)?;
    let db = Db::open(&ws.store.db_path())?;
    let namespace_id = ws.namespace_or(namespace)?;

    let (object_id, _binding) = resolve(&db, &namespace_id, &target)?;

    let obj = db
        .get_object(&object_id)?
        .ok_or_else(|| anyhow::anyhow!("object referenced but missing: {}", object_id.as_str()))?;

    println!("id:      {}", obj.id.as_str());
    println!("kind:    {:?}", obj.kind);
    match &obj.content {
        ContentRef::Blob { hash } => println!("blob:    {hash}"),
        ContentRef::Directory { entries } => {
            println!("entries:");
            for (name, entry) in entries {
                let mark = if entry.executable {
                    " (executable)"
                } else {
                    ""
                };
                println!("  {name} -> {}{mark}", entry.id.as_str());
            }
        }
    }
    println!("created: {}", obj.created.to_rfc3339());
    Ok(())
}
