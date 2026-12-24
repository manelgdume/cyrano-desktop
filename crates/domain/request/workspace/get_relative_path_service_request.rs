/// A path and the workspace root it belongs to.
#[derive(Debug, Clone, Copy)]
pub struct GetRelativePathServiceRequest<'a> {
    pub root: &'a str,
    pub path: &'a str,
}
