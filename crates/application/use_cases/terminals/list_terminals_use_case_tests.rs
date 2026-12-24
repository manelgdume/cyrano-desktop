use super::*;
use cyrano_domain::entities::{ProjectId, Terminal, TerminalId};
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::ports::MockIsShellOpen;
use cyrano_domain::repositories::MockTerminalRepository;
use cyrano_shared::errors::ErrorKind;
use time::OffsetDateTime;
use uuid::Uuid;

const OPEN: TerminalId = TerminalId(Uuid::from_u128(1));
const EXITED: TerminalId = TerminalId(Uuid::from_u128(2));

fn terminal(id: TerminalId) -> Terminal {
    Terminal {
        id,
        project_id: ProjectId(Uuid::nil()),
        title: "Terminal 1".into(),
        branch: None,
        cwd: "/code/app".into(),
        created_at: OffsetDateTime::UNIX_EPOCH,
    }
}

async fn list(terminals: MockTerminalRepository) -> Result<Vec<TerminalState>, DomainError> {
    let mut is_open = MockIsShellOpen::default();
    is_open.expect_execute().returning(|id| id == OPEN);
    let use_case = ListTerminalsUseCase::new(ListTerminalsUseCaseDeps {
        terminals: Arc::new(terminals),
        is_open: Arc::new(is_open),
    });
    Ok(use_case.execute().await?.terminals)
}

#[tokio::test]
async fn each_terminal_says_whether_its_shell_is_running() {
    let mut terminals = MockTerminalRepository::default();
    terminals
        .expect_list()
        .times(1)
        .returning(|| Ok(vec![terminal(EXITED), terminal(OPEN)]));

    let listed = list(terminals).await;

    let expected = [(EXITED, false), (OPEN, true)].map(|(id, is_open)| TerminalState {
        terminal: terminal(id),
        is_open,
    });
    assert_eq!(listed, Ok(expected.to_vec()));
}

#[tokio::test]
async fn a_storage_failure_is_passed_on() {
    let mut terminals = MockTerminalRepository::default();
    terminals
        .expect_list()
        .times(1)
        .returning(|| Err(StorageError::unavailable("disk full")));

    let error = list(terminals).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
