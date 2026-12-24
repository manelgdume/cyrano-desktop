use super::*;
use crate::repositories::projects::{SqliteProjectRepository, SqliteProjectRepositoryDeps};
use cyrano_domain::entities::Project;
use cyrano_domain::repositories::ProjectRepository;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

const API: ProjectId = ProjectId(Uuid::from_u128(1));
const WEB: ProjectId = ProjectId(Uuid::from_u128(2));

/// With the projects `API` and `WEB`, and nothing else.
async fn repositories() -> (SqliteTerminalRepository, SqliteProjectRepository) {
    let database = Arc::new(SqliteClient::open_in_memory().await.unwrap());
    let projects = SqliteProjectRepository::new(SqliteProjectRepositoryDeps {
        database: database.clone(),
    });
    for (id, folder) in [(API, "/code/api"), (WEB, "/code/web")] {
        let project = Project::new(id, "app", folder, OffsetDateTime::UNIX_EPOCH).unwrap();
        projects.save(&project).await.unwrap();
    }
    let terminals = SqliteTerminalRepository::new(SqliteTerminalRepositoryDeps { database });
    (terminals, projects)
}

/// The higher the number, the later it was opened.
fn terminal(number: u8, project_id: ProjectId) -> Terminal {
    Terminal {
        id: TerminalId(Uuid::from_u128(number.into())),
        project_id,
        title: format!("Terminal {number}"),
        branch: Some("agent/fix".into()),
        cwd: "/wt/a".into(),
        created_at: OffsetDateTime::UNIX_EPOCH + Duration::minutes(number.into()),
    }
}

#[tokio::test]
async fn terminals_are_listed_oldest_first_all_or_those_of_a_project() {
    let (terminals, _) = repositories().await;
    for terminal in [terminal(3, API), terminal(2, WEB), terminal(1, API)] {
        terminals.create(&terminal).await.unwrap();
    }

    let all = terminals.list().await;
    let of_api = terminals.list_by_project(API).await;

    assert_eq!(
        all,
        Ok(vec![terminal(1, API), terminal(2, WEB), terminal(3, API)])
    );
    assert_eq!(of_api, Ok(vec![terminal(1, API), terminal(3, API)]));
}

#[tokio::test]
async fn a_deleted_terminal_is_gone_and_the_others_stay() {
    let (terminals, _) = repositories().await;
    for terminal in [terminal(1, API), terminal(2, API)] {
        terminals.create(&terminal).await.unwrap();
    }

    terminals.delete(terminal(1, API).id).await.unwrap();

    assert_eq!(terminals.get(terminal(1, API).id).await, Ok(None));
    assert_eq!(
        terminals.get(terminal(2, API).id).await,
        Ok(Some(terminal(2, API)))
    );
}

#[tokio::test]
async fn a_project_takes_its_terminals_with_it() {
    let (terminals, projects) = repositories().await;
    for terminal in [terminal(1, API), terminal(2, WEB)] {
        terminals.create(&terminal).await.unwrap();
    }

    projects.delete(API).await.unwrap();

    assert_eq!(terminals.list().await, Ok(vec![terminal(2, WEB)]));
}
