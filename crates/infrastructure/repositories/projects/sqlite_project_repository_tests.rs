use super::*;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

fn project(number: u32, path: &str) -> Project {
    let created_at = OffsetDateTime::UNIX_EPOCH + Duration::milliseconds(number.into());
    Project::new(ProjectId(Uuid::from_u128(number.into())), "api", path, created_at).unwrap()
}

async fn repository() -> SqliteProjectRepository {
    let database = Arc::new(SqliteClient::open_in_memory().await.unwrap());
    SqliteProjectRepository::new(SqliteProjectRepositoryDeps { database })
}

#[tokio::test]
async fn projects_are_found_by_id_and_by_path_and_listed_oldest_first() {
    let projects = repository().await;
    let (first, second) = (project(1, "/code/a"), project(2, "/code/b"));

    projects.save(&second).await.unwrap();
    projects.save(&first).await.unwrap();

    assert_eq!(projects.get(first.id).await, Ok(Some(first.clone())));
    assert_eq!(projects.get_by_path("/code/b").await, Ok(Some(second.clone())));
    assert_eq!(projects.get_by_path("/code/c").await, Ok(None));
    assert_eq!(projects.list().await, Ok(vec![first, second]));
}

#[tokio::test]
async fn saving_again_updates_the_project_and_deleting_it_forgets_it() {
    let projects = repository().await;
    let moved = Project {
        name: "web".into(),
        ..project(1, "/code/web")
    };

    projects.save(&project(1, "/code/a")).await.unwrap();
    projects.save(&moved).await.unwrap();
    assert_eq!(projects.list().await, Ok(vec![moved.clone()]));

    projects.delete(moved.id).await.unwrap();
    assert_eq!(projects.get(moved.id).await, Ok(None));
}
