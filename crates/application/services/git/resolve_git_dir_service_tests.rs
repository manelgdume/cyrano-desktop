use super::*;
use crate::request::GitTarget;
use crate::response::{GetProjectServiceResponse, GetSessionServiceResponse};
use crate::services::{MockGetProjectService, MockGetSessionService};
use cyrano_domain::entities::{Project, ProjectId, Session, SessionId};
use cyrano_shared::errors::ErrorKind;
use time::OffsetDateTime;
use uuid::Uuid;

const PROJECT: ProjectId = ProjectId(Uuid::from_u128(1));
const SESSION: SessionId = SessionId(Uuid::from_u128(2));

/// The one in `/code/app`.
fn found_project() -> MockGetProjectService {
    let mut get_project = MockGetProjectService::default();
    get_project
        .expect_execute()
        .withf(|request| request.id == PROJECT)
        .times(1)
        .returning(|_| {
            let project = Project::new(PROJECT, "app", "/code/app", OffsetDateTime::UNIX_EPOCH).unwrap();
            Ok(GetProjectServiceResponse { project })
        });
    get_project
}

fn found_session(worktree_path: Option<&'static str>) -> MockGetSessionService {
    let mut get_session = MockGetSessionService::default();
    get_session
        .expect_execute()
        .withf(|request| request.id == SESSION)
        .times(1)
        .returning(move |_| {
            let session = Session {
                worktree_path: worktree_path.map(String::from),
                ..Session::new(SESSION, PROJECT, OffsetDateTime::UNIX_EPOCH)
            };
            Ok(GetSessionServiceResponse { session })
        });
    get_session
}

async fn resolve(
    get_project: MockGetProjectService,
    get_session: MockGetSessionService,
    session_id: Option<SessionId>,
) -> Result<String, DomainError> {
    let service = ResolveGitDirService::new(ResolveGitDirServiceDeps {
        get_project: Arc::new(get_project),
        get_session: Arc::new(get_session),
    });
    let target = GitTarget {
        project_id: PROJECT,
        session_id,
    };
    let response = service.execute(ResolveGitDirServiceRequest { target }).await?;
    Ok(response.dir)
}

#[tokio::test]
async fn git_runs_in_the_project_when_there_is_no_session() {
    let dir = resolve(found_project(), MockGetSessionService::default(), None).await;

    assert_eq!(dir.as_deref(), Ok("/code/app"));
}

#[tokio::test]
async fn git_runs_in_the_sessions_worktree_or_else_in_the_project() {
    for (worktree_path, expected) in [(Some("/wt/a"), "/wt/a"), (None, "/code/app")] {
        let dir = resolve(found_project(), found_session(worktree_path), Some(SESSION)).await;

        assert_eq!(dir.as_deref(), Ok(expected), "{worktree_path:?}");
    }
}

#[tokio::test]
async fn a_project_that_does_not_exist_has_no_folder() {
    let mut get_project = MockGetProjectService::default();
    get_project
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "project not found")));

    let dir = resolve(get_project, MockGetSessionService::default(), Some(SESSION)).await;

    assert_eq!(dir.unwrap_err().kind, ErrorKind::NotFound);
}

/// Falling back to the project would run git on the wrong files.
#[tokio::test]
async fn a_session_that_does_not_exist_has_no_folder() {
    let mut get_session = MockGetSessionService::default();
    get_session
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "session not found")));

    let dir = resolve(found_project(), get_session, Some(SESSION)).await;

    assert_eq!(dir.unwrap_err().kind, ErrorKind::NotFound);
}
