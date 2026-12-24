use crate::request::CreateProjectUseCaseRequest;
use crate::response::CreateProjectUseCaseResponse;
use cyrano_domain::entities::{Project, ProjectId, WorkspacePath};
use cyrano_domain::exceptions::ProjectError;
use cyrano_domain::ports::{CurrentTime, FileExists, GenerateId};
use cyrano_domain::repositories::ProjectRepository;
use cyrano_domain::request::{DeriveProjectNameServiceRequest, NormalizePathServiceRequest};
use cyrano_domain::services::{DeriveProjectNameService, NormalizePathService};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`CreateProjectUseCase`] needs.
pub struct CreateProjectUseCaseDeps {
    pub projects: Arc<dyn ProjectRepository>,
    pub ids: Arc<dyn GenerateId>,
    pub clock: Arc<dyn CurrentTime>,
    pub file_exists: Arc<dyn FileExists>,
}

/// "Add project" / "Open folder…": registers a local folder. Adding the same folder twice
/// returns the existing project.
pub struct CreateProjectUseCase {
    deps: CreateProjectUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl CreateProjectUseCase {
    pub fn new(deps: CreateProjectUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(
        &self,
        request: CreateProjectUseCaseRequest<'a>,
    ) -> Result<CreateProjectUseCaseResponse, DomainError> {
        let CreateProjectUseCaseRequest { root_path } = request;
        let normalized = NormalizePathService::new().execute(NormalizePathServiceRequest { path: root_path });
        if let Some(existing) = self.find_same_folder(&normalized.path).await? {
            return Ok(CreateProjectUseCaseResponse { project: existing });
        }
        self.require_folder(root_path).await?;
        let project = Project::new(
            ProjectId(self.deps.ids.execute()),
            DeriveProjectNameService::new()
                .execute(DeriveProjectNameServiceRequest { path: root_path })
                .name,
            normalized.display,
            self.deps.clock.execute(),
        )?;
        self.deps.projects.save(&project).await?;
        Ok(CreateProjectUseCaseResponse { project })
    }
}

impl CreateProjectUseCase {
    /// The project of this folder, whatever casing either was written in.
    async fn find_same_folder(&self, key: &str) -> Result<Option<Project>, DomainError> {
        let normalize = NormalizePathService::new();
        Ok(self.deps.projects.list().await?.into_iter().find(|project| {
            normalize
                .execute(NormalizePathServiceRequest {
                    path: &project.root_path,
                })
                .path
                == key
        }))
    }

    /// A project is a folder that exists: a mistyped or removed path would only fail later,
    /// on the agent's first command.
    async fn require_folder(&self, root_path: &str) -> Result<(), DomainError> {
        let exists = self
            .deps
            .file_exists
            .execute(WorkspacePath {
                root: root_path,
                path: root_path,
            })
            .await
            .unwrap_or(false);
        if !exists {
            return Err(ProjectError::InvalidValue {
                field: "path",
                reason: format!("the folder {root_path} does not exist"),
            }
            .into());
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "create_project_use_case_tests.rs"]
mod tests;
