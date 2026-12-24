/// A path and the workspace root it must stay inside. `path` may be relative to `root` or
/// absolute.
#[derive(Debug, Clone, Copy)]
pub struct ResolvePathServiceRequest<'a> {
    pub root: &'a str,
    pub path: &'a str,
}
