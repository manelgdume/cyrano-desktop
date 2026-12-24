/// What [`ResolveToolPathService`](crate::services::ResolveToolPathService) gives back.
pub struct ResolveToolPathServiceResponse {
    /// Where the file is, kept inside the workspace.
    pub absolute: String,
    /// How the tool reports it to the model and the UI.
    pub relative: String,
}
