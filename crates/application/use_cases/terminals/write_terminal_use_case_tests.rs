use super::*;
use cyrano_domain::entities::TerminalId;
use cyrano_domain::exceptions::{TerminalError, TerminalResult};
use cyrano_domain::ports::MockWriteShell;
use cyrano_shared::errors::ErrorKind;
use uuid::Uuid;

const TERMINAL: TerminalId = TerminalId(Uuid::from_u128(1));

/// Types `ñ` and Enter, which the shell takes like this.
fn run(written: TerminalResult<()>) -> Result<(), DomainError> {
    let mut write = MockWriteShell::default();
    write
        .expect_execute()
        .withf(|input| input.id == TERMINAL && input.data == "ñ\r".as_bytes())
        .times(1)
        .return_const(written);
    let use_case = WriteTerminalUseCase::new(WriteTerminalUseCaseDeps {
        write: Arc::new(write),
    });
    use_case.execute(WriteTerminalUseCaseRequest {
        id: TERMINAL,
        data: "ñ\r".into(),
    })
}

#[test]
fn what_is_typed_reaches_the_shell_as_it_is() {
    assert_eq!(run(Ok(())), Ok(()));
}

#[test]
fn typing_in_a_shell_that_is_gone_is_an_error() {
    let error = run(Err(TerminalError::failed("no such shell"))).unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
