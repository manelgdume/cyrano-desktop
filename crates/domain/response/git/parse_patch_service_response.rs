use crate::entities::FilePatch;

/// What [`ParsePatchService`](crate::services::ParsePatchService) gives back.
pub struct ParsePatchServiceResponse {
    pub files: Vec<FilePatch>,
}
