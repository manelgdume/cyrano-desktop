use super::*;
use cyrano_application::use_cases::plugins::MockInstallSkillsUseCase;
use cyrano_shared::errors::{DomainError, ErrorKind};
use tauri::test::mock_app;
use tauri::Manager;

#[tokio::test]
async fn it_installs_the_ones_chosen_or_says_why_not() {
    let taken = DomainError::new(ErrorKind::InvalidInput, "taken");
    for (result, message) in [(Ok(()), None), (Err(taken), Some("taken"))] {
        let mut install_skills = MockInstallSkillsUseCase::default();
        install_skills
            .expect_execute()
            .withf(|request| {
                (request.source.as_str(), &request.paths[..]) == ("acme/skills", &["pdf".into()])
            })
            .times(1)
            .return_const(result);
        let app = mock_app();
        app.manage(install_skills);
        let request = InstallSkillsCommandRequest {
            source: "acme/skills".into(),
            paths: vec!["pdf".into()],
        };

        let result = install_skills_command(app.state(), request).await;

        let error = result.err().map(|error| error.message);
        assert_eq!(error.as_deref(), message, "{message:?}");
    }
}
