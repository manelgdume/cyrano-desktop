use super::*;
use crate::repositories::projects::{SqliteProjectRepository, SqliteProjectRepositoryDeps};
use cyrano_domain::entities::{Project, ProjectId};
use cyrano_domain::repositories::ProjectRepository;
use std::sync::Arc;
use time::OffsetDateTime;
use uuid::Uuid;

fn project() -> Project {
    Project::new(
        ProjectId(Uuid::from_u128(1)),
        "api",
        "/code/api",
        OffsetDateTime::UNIX_EPOCH,
    )
    .unwrap()
}

fn projects(database: &Arc<SqliteClient>) -> SqliteProjectRepository {
    let database = database.clone();
    SqliteProjectRepository::new(SqliteProjectRepositoryDeps { database })
}

#[tokio::test]
async fn what_was_saved_is_there_when_the_database_opens_again() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("cyrano.db");
    let database = Arc::new(SqliteClient::open(&path).await.unwrap());
    projects(&database).save(&project()).await.unwrap();
    database.pool.close().await;

    let database = Arc::new(SqliteClient::open(&path).await.unwrap());

    assert_eq!(projects(&database).list().await, Ok(vec![project()]));
    database.pool.close().await;
}

#[tokio::test]
async fn a_file_that_is_not_a_database_is_an_error() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("cyrano.db");
    std::fs::write(
        &path,
        "not a database, but long enough to have a header of its own",
    )
    .unwrap();

    let Err(StorageError::Unavailable(reason)) = SqliteClient::open(&path).await else {
        panic!("it opened");
    };

    assert!(reason.contains("not a database"), "{reason}");
}
