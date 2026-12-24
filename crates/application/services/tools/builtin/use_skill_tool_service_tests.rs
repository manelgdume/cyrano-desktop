use super::*;
use cyrano_domain::entities::{PluginId, ProjectId, Session, SessionId, ToolCallId};
use cyrano_domain::exceptions::PluginError;
use cyrano_domain::ports::{MockListSkills, MockLocateSkillFiles, MockReadSkillFile};
use cyrano_domain::value_objects::SkillUse;
use mockall::predicate::eq;
use serde_json::Value;
use time::OffsetDateTime;
use uuid::Uuid;

const PDF: PluginId = PluginId(Uuid::from_u128(1));

fn skill(id: PluginId, name: &str, files: &[&str]) -> Skill {
    Skill {
        id,
        name: name.into(),
        description: String::new(),
        content: format!("Use {name}."),
        applies: SkillUse::WhenRelevant,
        files: files.iter().map(|file| file.to_string()).collect(),
    }
}

/// With the skill `pdf`, which has two files, and `brief`, which has none.
async fn run(read_file: MockReadSkillFile, input: Value) -> Result<ToolOutcome, String> {
    let mut skills = MockListSkills::default();
    skills.expect_execute().times(1).returning(|| {
        let brief = PluginId(Uuid::from_u128(2));
        vec![
            skill(PDF, "pdf", &["run.py", "docs/forms.md"]),
            skill(brief, "brief", &[]),
        ]
    });
    let mut locate_files = MockLocateSkillFiles::default();
    locate_files
        .expect_execute()
        .with(eq(PDF))
        .return_const("/data/skills/1");
    let service = UseSkillToolService::new(UseSkillToolServiceDeps {
        skills: Arc::new(skills),
        read_file: Arc::new(read_file),
        locate_files: Arc::new(locate_files),
    });
    let session = Session::new(
        SessionId(Uuid::nil()),
        ProjectId(Uuid::nil()),
        OffsetDateTime::UNIX_EPOCH,
    );
    let call = ToolInvocation {
        id: ToolCallId(Uuid::nil()),
        session: &session,
        root: "/code",
        name: "use_skill",
        input: &input,
    };
    service.execute(call).await
}

#[tokio::test]
async fn a_skill_gives_its_instructions_and_says_where_its_files_are() {
    let brief = run(MockReadSkillFile::default(), json!({"name": "Brief"})).await;
    let pdf = run(MockReadSkillFile::default(), json!({"name": "pdf", "file": ""}))
        .await
        .unwrap();

    let meta = json!({"name": "brief", "file": null});
    assert_eq!(brief, Ok(ToolOutcome::ok("Use brief.", meta)));
    assert!(pdf.content.starts_with("Use pdf."), "{}", pdf.content);
    let how_to_read = r#""file":"run.py""#;
    for part in ["/data/skills/1", "\nrun.py\ndocs/forms.md\n", how_to_read] {
        assert!(pdf.content.contains(part), "{part}");
    }
}

#[tokio::test]
async fn a_file_of_the_skill_is_read() {
    for path in ["docs/forms.md", "./docs/forms.md", r"docs\forms.md"] {
        let mut read_file = MockReadSkillFile::default();
        read_file
            .expect_execute()
            .withf(|id, path| (*id, path) == (PDF, "docs/forms.md"))
            .times(1)
            .returning(|_, _| Ok("Fill them.".into()));

        let outcome = run(read_file, json!({"name": "pdf", "file": path}))
            .await
            .unwrap();

        assert_eq!(outcome.content, "Fill them.", "{path}");
    }
}

/// The error lists what there is, so the model can try again.
#[tokio::test]
async fn what_is_not_there_is_refused() {
    for (input, reason) in [
        (json!({"name": "word"}), "There are: pdf, brief"),
        (
            json!({"name": "pdf", "file": "../../secret"}),
            "It has: run.py, docs/forms.md",
        ),
        (json!({}), "name"),
    ] {
        let error = run_refused(&input).await;

        assert!(error.contains(reason), "{input}: {error}");
    }
}

async fn run_refused(input: &Value) -> String {
    run(MockReadSkillFile::default(), input.clone())
        .await
        .unwrap_err()
}

#[tokio::test]
async fn a_file_that_can_not_be_read_says_why() {
    let mut read_file = MockReadSkillFile::default();
    read_file
        .expect_execute()
        .times(1)
        .returning(|_, _| Err(PluginError::skills_unavailable("run.py is not text")));

    let result = run(read_file, json!({"name": "pdf", "file": "run.py"})).await;

    assert_eq!(result, Err("run.py is not text".into()));
}
