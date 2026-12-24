use super::*;
use cyrano_domain::entities::SkillPackage;
use cyrano_domain::exceptions::PluginError;
use cyrano_domain::ports::MockReadSkillPackages;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;

fn package() -> SkillPackage {
    SkillPackage {
        path: "skills/pdf".into(),
        name: "pdf".into(),
        description: "For PDFs".into(),
        content: "Run it.".into(),
        files: vec![],
    }
}

async fn find(packages: MockReadSkillPackages, source: &str) -> Result<Vec<FoundSkill>, DomainError> {
    let use_case = FindSkillsUseCase::new(FindSkillsUseCaseDeps {
        packages: Arc::new(packages),
    });
    let source = source.into();
    let response = use_case.execute(FindSkillsUseCaseRequest { source }).await?;
    Ok(response.skills)
}

#[tokio::test]
async fn each_skill_comes_with_the_source_its_plugin_will_have() {
    let mut packages = MockReadSkillPackages::default();
    packages
        .expect_execute()
        .with(eq(SkillSource::parse("acme/skills").unwrap()))
        .times(1)
        .returning(|_| Ok(vec![package()]));

    let skills = find(packages, "acme/skills").await;

    let expected = FoundSkill {
        id: "https://github.com/acme/skills#skills/pdf".into(),
        package: package(),
    };
    assert_eq!(skills, Ok(vec![expected]));
}

#[tokio::test]
async fn a_source_that_is_wrong_or_out_of_reach_says_why() {
    let wrong = find(MockReadSkillPackages::default(), "skills").await;
    let mut packages = MockReadSkillPackages::default();
    packages
        .expect_execute()
        .times(1)
        .returning(|_| Err(PluginError::skills_unavailable("repository not found")));
    let missing = find(packages, "acme/nothing").await;

    assert_eq!(wrong.unwrap_err().kind, ErrorKind::InvalidInput);
    assert_eq!(missing.unwrap_err().kind, ErrorKind::Unavailable);
}
