use super::*;
use cyrano_application::response::{FindSkillsUseCaseResponse, FoundSkill};
use cyrano_application::use_cases::plugins::MockFindSkillsUseCase;
use cyrano_domain::entities::{SkillFile, SkillPackage};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};

fn app_with(find_skills: MockFindSkillsUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(find_skills);
    app
}

fn request() -> FindSkillsCommandRequest {
    FindSkillsCommandRequest {
        source: "acme/skills".into(),
    }
}

fn found() -> FoundSkill {
    FoundSkill {
        id: "https://github.com/acme/skills#pdf".into(),
        package: SkillPackage {
            path: "pdf".into(),
            name: "PDF".into(),
            description: "For PDFs".into(),
            content: "Run it.".into(),
            files: vec![SkillFile {
                path: "run.py".into(),
                bytes: vec![1],
            }],
        },
    }
}

#[tokio::test]
async fn the_ui_gets_what_is_needed_to_choose() {
    let mut find_skills = MockFindSkillsUseCase::default();
    find_skills
        .expect_execute()
        .withf(|request| request.source == "acme/skills")
        .times(1)
        .returning(|_| {
            Ok(FindSkillsUseCaseResponse {
                skills: vec![found()],
            })
        });
    let app = app_with(find_skills);

    let response = find_skills_command(app.state(), request()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"skills": [{
            "id": "https://github.com/acme/skills#pdf",
            "path": "pdf",
            "name": "PDF",
            "description": "For PDFs",
            "files": ["run.py"],
        }]})
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_message() {
    let mut find_skills = MockFindSkillsUseCase::default();
    find_skills
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::Unavailable, "could not download")));
    let app = app_with(find_skills);

    let error = find_skills_command(app.state(), request()).await.unwrap_err();

    assert_eq!(error.message, "could not download");
}
