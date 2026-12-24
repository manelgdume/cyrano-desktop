/// A path under a root. The path is absolute and already checked by
/// [`crate::services::ResolvePathService`]; adapters still refuse paths that resolve outside `root`
/// (symlinks).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkspacePath<'a> {
    pub root: &'a str,
    pub path: &'a str,
}
