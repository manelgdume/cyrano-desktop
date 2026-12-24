/// A path a tool was given and the workspace it runs in.
#[derive(Debug, Clone, Copy)]
pub struct ResolveToolPathServiceRequest<'a> {
    pub root: &'a str,
    pub path: &'a str,
}
