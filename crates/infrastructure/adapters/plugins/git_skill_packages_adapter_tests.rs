use super::*;
use crate::adapters::plugins::SuggestedSkillsAdapter;
use crate::clients::git::TestRepository;
use cyrano_domain::ports::ListSuggestedSkills;
use std::collections::HashMap;

async fn find(source: &SkillSource) -> PluginResult<Vec<SkillPackage>> {
    let adapter = GitSkillPackagesAdapter::new(GitSkillPackagesAdapterDeps {
        git: Arc::new(GitClient::new()),
    });
    adapter.execute(source).await
}

/// With the skill `pdf` on its branch `next`, which is not the one it opens on.
async fn repository() -> TestRepository {
    let repo = TestRepository::new().await;
    repo.run(&["switch", "-q", "-c", "next"]).await;
    std::fs::create_dir_all(Path::new(&repo.dir).join("skills/pdf")).unwrap();
    repo.write("skills/pdf/run.sh", "#!/bin/sh\necho 1\n");
    repo.commit("skills/pdf/SKILL.md", "Run it.").await;
    repo.run(&["add", "."]).await;
    repo.run(&["commit", "-qm", "script"]).await;
    repo
}

fn source(repo: &TestRepository, branch: Option<&str>, path: &str) -> SkillSource {
    SkillSource::Repository {
        url: format!("file:///{}", repo.dir.replace('\\', "/").trim_start_matches('/')),
        branch: branch.map(Into::into),
        path: path.into(),
    }
}

#[tokio::test]
async fn the_skills_of_a_repository_come_from_the_branch_and_the_folder_asked_for() {
    let repo = repository().await;

    let skills = find(&source(&repo, Some("next"), "skills")).await.unwrap();

    assert_eq!(skills.len(), 1);
    assert_eq!(
        (skills[0].path.as_str(), skills[0].name.as_str()),
        ("skills/pdf", "pdf")
    );
    assert_eq!(skills[0].files[0].bytes, b"#!/bin/sh\necho 1\n");
}

#[tokio::test]
async fn a_repository_or_a_branch_that_is_not_there_says_so() {
    let repo = repository().await;
    let missing = SkillSource::Repository {
        url: format!(
            "file:///{}",
            repo.beside("nothing").replace('\\', "/").trim_start_matches('/')
        ),
        branch: None,
        path: String::new(),
    };

    for source in [missing, source(&repo, Some("nothing"), "")] {
        let error = find(&source).await.unwrap_err().to_string();

        assert!(error.contains("could not download"), "{error}");
        assert!(error.contains("nothing"), "{error}");
    }
}

#[tokio::test]
async fn the_clone_is_deleted() {
    let repo = repository().await;
    let adapter = GitSkillPackagesAdapter::new(GitSkillPackagesAdapterDeps {
        git: Arc::new(GitClient::new()),
    });
    let folder = CloneFolder::new();
    let path = folder.0.clone();
    let url = repo.dir.clone();
    adapter.clone(&url, None, &path).await.unwrap();
    assert!(path.join(".git").is_dir());

    drop(folder);

    assert!(!path.exists());
}

#[tokio::test]
async fn a_folder_of_this_computer_is_read_where_it_is() {
    let repo = repository().await;
    let folder = format!("{}/skills/pdf", repo.dir.replace('\\', "/"));

    let skills = find(&SkillSource::Folder(folder)).await.unwrap();

    assert_eq!((skills[0].path.as_str(), skills[0].name.as_str()), ("", "pdf"));
}

/// Downloads every repository the app suggests skills of:
/// `cargo test -p cyrano-infrastructure suggested_skills_live -- --ignored`.
#[tokio::test]
#[ignore = "needs the network"]
async fn suggested_skills_live_are_where_the_app_says() {
    let mut paths: HashMap<String, Vec<String>> = HashMap::new();
    for skill in SuggestedSkillsAdapter::new().execute() {
        let (repository, path) = skill.id.split_once('#').unwrap();
        paths.entry(repository.into()).or_default().push(path.into());
    }

    let found = paths.iter().map(|(repository, paths)| async move {
        let skills = find(&SkillSource::parse(repository).unwrap()).await.unwrap();
        for path in paths {
            let skill = skills.iter().find(|skill| skill.path == *path);
            let skill = skill.unwrap_or_else(|| panic!("{repository} has no {path}"));
            assert!(!skill.description.is_empty(), "{path}");
            assert!(skill.content.len() < 100_000, "{path}");
        }
    });

    futures::future::join_all(found).await;
}
