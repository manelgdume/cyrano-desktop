use cyrano_domain::entities::ProjectId;

#[derive(Debug, Clone, Copy)]
pub struct ListBranchesUseCaseRequest {
    pub project_id: ProjectId,
}
