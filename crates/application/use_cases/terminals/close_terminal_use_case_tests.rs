use super::*;
use cyrano_domain::entities::TerminalId;
use cyrano_domain::exceptions::{StorageError, StorageResult, TerminalError, TerminalResult};
use cyrano_domain::ports::MockKillShell;
use cyrano_domain::repositories::MockTerminalRepository;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use uuid::Uuid;

const TERMINAL: TerminalId = TerminalId(Uuid::from_u128(1));

async fn close(killed: TerminalResult<()>, deleted: StorageResult<()>) -> Result<(), DomainError> {
    let mut kill = MockKillShell::default();
    kill.expect_execute()
        .with(eq(TERMINAL))
        .times(1)
        .return_const(killed);
    let mut terminals = MockTerminalRepository::default();
    terminals
        .expect_delete()
        .with(eq(TERMINAL))
        .times(1)
        .return_const(deleted);
    let use_case = CloseTerminalUseCase::new(CloseTerminalUseCaseDeps {
        terminals: Arc::new(terminals),
        kill: Arc::new(kill),
    });
    use_case
        .execute(CloseTerminalUseCaseRequest { id: TERMINAL })
        .await
}

#[tokio::test]
async fn it_goes_with_its_shell_even_if_it_had_already_exited() {
    for killed in [Ok(()), Err(TerminalError::failed("no such shell"))] {
        let result = close(killed.clone(), Ok(())).await;

        assert_eq!(result, Ok(()), "{killed:?}");
    }
}

#[tokio::test]
async fn a_storage_failure_is_passed_on() {
    let error = close(Ok(()), Err(StorageError::unavailable("disk full")))
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
