/// What [`NormalizePathService`](crate::services::NormalizePathService) gives back.
pub struct NormalizePathServiceResponse {
    /// The form to compare: lower case for Windows paths, which ignore case.
    pub path: String,
    /// The form to keep and show: the user's own casing.
    pub display: String,
}
