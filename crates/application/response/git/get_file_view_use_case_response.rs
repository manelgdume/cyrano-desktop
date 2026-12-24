use cyrano_domain::entities::FileDiff;
use cyrano_domain::entities::FileVersions;

pub struct GetFileViewUseCaseResponse {
    pub path: String,
    pub versions: FileVersions,
    /// HEAD → index.
    pub staged: FileDiff,
    /// Index (or HEAD) → working tree.
    pub unstaged: FileDiff,
}
