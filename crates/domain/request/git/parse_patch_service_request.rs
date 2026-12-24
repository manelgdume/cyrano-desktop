/// What [`ParsePatchService`](crate::services::ParsePatchService) takes.
pub struct ParsePatchServiceRequest<'a> {
    /// A unified patch as `git diff --no-renames` prints it.
    pub patch: &'a str,
}
