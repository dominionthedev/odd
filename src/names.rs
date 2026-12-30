use anyhow::{bail, Result};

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
