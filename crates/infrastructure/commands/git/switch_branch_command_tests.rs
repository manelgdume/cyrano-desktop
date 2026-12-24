use super::*;
use crate::ipc::IpcErrorKind;
use crate::response::RepoStatusResponse;
use cyrano_application::response::SwitchBranchUseCaseResponse;
use cyrano_application::use_cases::git::MockSwitchBranchUseCase;
use cyrano_domain::entities::{ProjectId, RepoStatus};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const PROJECT: ProjectId = ProjectId(Uuid::from_u128(1));

fn app_with(switch_branch: MockSwitchBranchUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(switch_branch);
    app
}

fn request() -> SwitchBranchCommandRequest {
    SwitchBranchCommandRequest {
        project_id: PROJECT.to_string(),
        branch: "fix".into(),
        create: false,
        start: None,
    }
}

fn status() -> RepoStatus {
    RepoStatus {
        branch: Some("main".into()),
        ahead: 1,
        ..RepoStatus::default()
    }
}

#[tokio::test]
async fn it_switches_to_a_branch_and_gives_the_status() {
    let mut switch_branch = MockSwitchBranchUseCase::default();
    switch_branch
        .expect_execute()
        .withf(|request| {
            (
                request.project_id,
                request.branch.as_str(),
                request.create,
                request.start.as_deref(),
            ) == (PROJECT, "fix", false, None)
        })
        .times(1)
        .returning(|_| Ok(SwitchBranchUseCaseResponse { status: status() }));
    let app = app_with(switch_branch);

    let response = switch_branch_command(app.state(), request()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"status": RepoStatusResponse::from(status())})
    );
}

#[tokio::test]
async fn a_new_branch_can_start_from_another_one() {
    let mut switch_branch = MockSwitchBranchUseCase::default();
    switch_branch
        .expect_execute()
        .withf(|request| {
            (request.branch.as_str(), request.create, request.start.as_deref()) == ("fix", true, Some("dev"))
        })
        .times(1)
        .returning(|_| Ok(SwitchBranchUseCaseResponse { status: status() }));
    let app = app_with(switch_branch);

    let result = switch_branch_command(
        app.state(),
        SwitchBranchCommandRequest {
            create: true,
            start: Some("dev".into()),
            ..request()
        },
    )
    .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn an_id_that_is_not_one_is_refused() {
    let app = app_with(MockSwitchBranchUseCase::default());

    let error = switch_branch_command(
        app.state(),
        SwitchBranchCommandRequest {
            project_id: "nope".into(),
            ..request()
        },
    )
    .await
    .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::InvalidInput, "invalid project id `nope`")
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut switch_branch = MockSwitchBranchUseCase::default();
    switch_branch.expect_execute().times(1).returning(|_| {
        Err(DomainError::new(
            ErrorKind::Conflict,
            "there are changes that would be lost",
        ))
    });
    let app = app_with(switch_branch);

    let error = switch_branch_command(app.state(), request()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Conflict, "there are changes that would be lost")
    );
}
