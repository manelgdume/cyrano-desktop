use super::*;
use cyrano_domain::entities::{ProjectId, SessionId};
use cyrano_domain::exceptions::GitError;
use cyrano_domain::ports::MockListWorktrees;
use cyrano_domain::repositories::MockSessionRepository;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use time::OffsetDateTime;
use uuid::Uuid;

const WAITING: SessionId = SessionId(Uuid::from_u128(1));
const WORKING: SessionId = SessionId(Uuid::from_u128(2));
const ARCHIVED: SessionId = SessionId(Uuid::from_u128(3));

fn agent(id: SessionId, worktree_path: Option<&str>) -> Session {
    Session {
        worktree_path: worktree_path.map(String::from),
        ..Session::new(id, ProjectId(Uuid::nil()), OffsetDateTime::UNIX_EPOCH)
    }
}

/// An agent without a worktree, one in `/wt/working` and an archived one in `/wt/archived`.
fn sessions() -> MockSessionRepository {
    let mut sessions = MockSessionRepository::default();
    sessions
        .expect_list_active()
        .times(1)
        .returning(|| Ok(vec![agent(WAITING, None), agent(WORKING, Some("/wt/working"))]));
    sessions
        .expect_list_archived()
        .times(1)
        .returning(|| Ok(vec![agent(ARCHIVED, Some("/wt/archived"))]));
    sessions
}

fn worktree(path: &str) -> Worktree {
    Worktree {
        path: path.into(),
        branch: None,
        main: path == "/code/app",
    }
}

fn service(list: MockListWorktrees, sessions: MockSessionRepository) -> ListRepoWorktreesService {
    ListRepoWorktreesService::new(ListRepoWorktreesServiceDeps {
        list: Arc::new(list),
        sessions: Arc::new(sessions),
    })
}

/// An archived agent can be opened again, so its worktree is not free to delete.
#[tokio::test]
async fn a_worktree_belongs_to_its_agent_even_when_archived() {
    let mut list = MockListWorktrees::default();
    list.expect_execute()
        .with(eq("/code/app"))
        .times(1)
        .returning(|_| {
            let paths = ["/code/app", "/wt/archived", "/wt/mine", "/wt/working"];
            Ok(paths.map(worktree).to_vec())
        });

    let response = service(list, sessions())
        .execute(ListRepoWorktreesServiceRequest { dir: "/code/app" })
        .await
        .unwrap();

    let owners: Vec<_> = response
        .worktrees
        .into_iter()
        .map(|listed| (listed.worktree, listed.session_id))
        .collect();
    assert_eq!(
        owners,
        [
            (worktree("/code/app"), None),
            (worktree("/wt/archived"), Some(ARCHIVED)),
            (worktree("/wt/mine"), None),
            (worktree("/wt/working"), Some(WORKING)),
        ]
    );
}

#[tokio::test]
async fn a_git_failure_is_passed_on() {
    let mut list = MockListWorktrees::default();
    list.expect_execute()
        .times(1)
        .returning(|_| Err(GitError::command_failed("not a repository")));

    let error = service(list, sessions())
        .execute(ListRepoWorktreesServiceRequest { dir: "/code/app" })
        .await
        .err()
        .unwrap();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
