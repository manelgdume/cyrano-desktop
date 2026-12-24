use super::*;
use cyrano_domain::entities::{Project, ProjectId};
use cyrano_domain::repositories::MockProjectRepository;
use time::OffsetDateTime;
use uuid::Uuid;

fn project(id: u128, name: &str) -> Project {
    let id = ProjectId(Uuid::from_u128(id));
    Project::new(id, name, "/code/app", OffsetDateTime::UNIX_EPOCH).unwrap()
}

#[tokio::test]
async fn every_project_is_listed_in_the_order_it_is_stored() {
    let mut projects = MockProjectRepository::default();
    projects
        .expect_list()
        .times(1)
        .returning(|| Ok(vec![project(1, "web"), project(2, "api")]));
    let use_case = ListProjectsUseCase::new(ListProjectsUseCaseDeps {
        projects: Arc::new(projects),
    });

    let response = use_case.execute().await;

    assert_eq!(response.unwrap().projects, [project(1, "web"), project(2, "api")]);
}
