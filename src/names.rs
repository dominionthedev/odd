/// Whether `s` names exactly one thing directly inside a directory, so
/// joining it to a path can't escape or land somewhere deeper.
pub fn is_path_component(s: &str) -> bool {
    !matches!(s, "" | "." | "..") && !s.contains(['/', '\0'])
}
