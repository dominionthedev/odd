use anyhow::{bail, Result};

use crate::model::ObjectId;

/// Whether `s` names exactly one thing directly inside a directory, so
/// joining it to a path can't escape or land somewhere deeper.
pub fn is_path_component(s: &str) -> bool {
    !matches!(s, "" | "." | "..") && !s.contains(['/', '\0'])
}

/// Tree entries become file names on `resurrect`.
pub fn check_entry_name(name: &str) -> Result<()> {
    if !is_path_component(name) {
        bail!("invalid entry name '{name}': must be a single file name, without '/'");
    }
    Ok(())
}

/// A name shaped like an object id would always resolve as the id, so
/// whatever is bound to it could never be reached by name.
pub fn check_binding_name(name: &str) -> Result<()> {
    if name.is_empty() {
        bail!("a name can't be empty");
    }
    if ObjectId::looks_like_id(name) {
        bail!("'{name}' looks like an object id, so it can't be a name; pick another");
    }
    Ok(())
}

/// Namespaces appear on their own in locators, which are read back trimmed.
pub fn check_namespace(name: &str) -> Result<()> {
    if name.is_empty() || name.trim() != name || name.contains([':', '/']) {
        bail!("invalid namespace '{name}': it can't be empty, padded, or contain ':' or '/'");
    }
    Ok(())
}
