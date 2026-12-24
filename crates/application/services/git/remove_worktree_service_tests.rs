use super::*;
use cyrano_domain::entities::{Project, ProjectId, Session, SessionId};
use cyrano_domain::exceptions::GitError;
use cyrano_domain::ports::MockDeleteWorktree;
use cyrano_shared::errors::ErrorKind;
use time::OffsetDateTime;
use uuid::Uuid;

const PROJECT: ProjectId = ProjectId(Uuid::from_u128(1));

fn agent(worktree_path: Option<&str>) -> Session {
    let id = SessionId(Uuid::from_u128(2));
    Session {
        worktree_path: worktree_path.map(String::from),
        ..Session::new(id, PROJECT, OffsetDateTime::UNIX_EPOCH)
    }
}

async fn remove(
    delete_worktree: MockDeleteWorktree,
    session: Session,
    force: bool,
) -> Result<(), DomainError> {
    let service = RemoveWorktreeService::new(RemoveWorktreeServiceDeps {
        delete_worktree: Arc::new(delete_worktree),
    });
    let project = Project::new(PROJECT, "app", "/code/app", OffsetDateTime::UNIX_EPOCH).unwrap();
    service
        .execute(RemoveWorktreeServiceRequest {
            session: &session,
            project: &project,
            force,
        })
        .await
}

#[tokio::test]
async fn the_worktree_of_the_session_is_deleted_by_force_only_when_asked() {
    for force in [false, true] {
        let mut delete_worktree = MockDeleteWorktree::default();
        delete_worktree
            .expect_execute()
            .withf(move |input| input.repo == "/code/app" && input.path == "/wt/a" && input.force == force)
            .times(1)
            .returning(|_| Ok(()));

        let result = remove(delete_worktree, agent(Some("/wt/a")), force).await;

        assert_eq!(result, Ok(()), "force: {force}");
    }
}

#[tokio::test]
async fn a_session_without_a_worktree_has_nothing_to_delete() {
    let result = remove(MockDeleteWorktree::default(), agent(None), true).await;

    assert_eq!(result, Ok(()));
}

#[tokio::test]
async fn a_worktree_with_work_in_it_that_git_keeps_is_an_error() {
    let mut delete_worktree = MockDeleteWorktree::default();
    delete_worktree
        .expect_execute()
        .times(1)
        .returning(|_| Err(GitError::command_failed("contains modified files")));

    let error = remove(delete_worktree, agent(Some("/wt/a")), false)
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
    assert!(error.message.contains("contains modified files"), "{error}");
}

#[tokio::test]
async fn the_worktree_of_a_subagent_is_its_parents_and_stays() {
    let subagent = Session {
        parent_id: Some(SessionId(Uuid::from_u128(3))),
        ..agent(Some("/wt/a"))
    };

    let result = remove(MockDeleteWorktree::default(), subagent, true).await;

    assert_eq!(result, Ok(()));
}
