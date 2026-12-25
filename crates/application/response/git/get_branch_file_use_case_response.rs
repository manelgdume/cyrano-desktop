use cyrano_domain::entities::BranchFile;

/// What [`GetBranchFileUseCase`](crate::use_cases::git::GetBranchFileUseCase) gives back.
pub struct GetBranchFileUseCaseResponse {
    pub file: BranchFile,
}
