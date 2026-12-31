use anyhow::Result;
use std::path::PathBuf;

use crate::storage::Workspace;

pub fn run(at: Option<PathBuf>, namespace: Option<String>) -> Result<()> {
    let at = at.unwrap_or(std::env::current_dir()?);
    let ws = Workspace::init(&at, namespace)?;
    println!("Initialized odd workspace at {}", ws.odd_dir.display());
    println!("  namespace: {}", ws.namespace);
    Ok(())
}
