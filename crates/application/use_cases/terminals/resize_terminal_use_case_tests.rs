use super::*;
use cyrano_domain::entities::TerminalId;
use cyrano_domain::ports::MockResizeShell;
use uuid::Uuid;

const TERMINAL: TerminalId = TerminalId(Uuid::from_u128(1));

/// A panel being closed or laid out has almost no size.
#[test]
fn a_shell_always_has_some_room() {
    for ((cols, rows), given) in [
        ((120, 40), (120, 40)),
        ((0, 0), (10, 4)),
        ((9, 5), (10, 5)),
        ((11, 3), (11, 4)),
    ] {
        let mut resize = MockResizeShell::default();
        resize
            .expect_execute()
            .withf(move |input| input.id == TERMINAL && (input.cols, input.rows) == given)
            .times(1)
            .returning(|_| Ok(()));
        let use_case = ResizeTerminalUseCase::new(ResizeTerminalUseCaseDeps {
            resize: Arc::new(resize),
        });

        let result = use_case.execute(ResizeTerminalUseCaseRequest {
            id: TERMINAL,
            cols,
            rows,
        });

        assert_eq!(result, Ok(()), "{cols} x {rows}");
    }
}
