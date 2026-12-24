use super::*;
use crate::clients::git::TestRepository;
use std::ops::Deref;

/// A repository and the adapter that changes it.
struct Repo {
    base: TestRepository,
    tags: GitTagsAdapter,
}

impl Deref for Repo {
    type Target = TestRepository;

    fn deref(&self) -> &TestRepository {
        &self.base
    }
}

impl Repo {
    fn of(base: TestRepository) -> Self {
        let git = base.git.clone();
        Self {
            tags: GitTagsAdapter::new(GitTagsAdapterDeps { git }),
            base,
        }
    }

    async fn new() -> Self {
        Self::of(TestRepository::new().await)
    }

    async fn create_tag(&self, name: &str, message: Option<&str>) {
        let dir = &self.dir;
        CreateTag::execute(&self.tags, CreateTagInput { dir, name, message })
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn a_tag_shows_its_message() {
    let repo = Repo::new().await;
    repo.create_tag("v2", Some("second release")).await;

    let tags = ListTags::execute(&repo.tags, &repo.dir).await.unwrap();

    assert_eq!(
        tags,
        [Tag {
            name: "v2".into(),
            summary: "second release".into()
        }]
    );
}

#[tokio::test]
async fn tags_are_pushed_together_and_deleted_one_by_one() {
    let repo = Repo::new().await;
    repo.create_remote("team/two").await;
    repo.create_tag("v1", None).await;
    repo.create_tag("v2", None).await;
    let (dir, remote, name) = (repo.dir.as_str(), "team/two", "v1");

    PushTags::execute(&repo.tags, dir).await.unwrap();
    DeleteTag::execute(&repo.tags, DeleteTagInput { dir, name })
        .await
        .unwrap();
    DeleteRemoteTag::execute(&repo.tags, DeleteRemoteTagInput { dir, remote, name })
        .await
        .unwrap();

    assert_eq!(repo.run(&["tag"]).await, "v2\n");
    let left = ListRemoteTags::execute(&repo.tags, ListRemoteTagsInput { dir, remote }).await;
    assert_eq!(left, Ok(vec!["v2".to_string()]));
}
