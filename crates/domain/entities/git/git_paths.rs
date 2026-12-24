/// Files of a repository: what stage, unstage and discard act on.
#[derive(Debug, Clone, Copy)]
pub struct GitPaths<'a> {
    pub dir: &'a str,
    pub paths: &'a [String],
}
