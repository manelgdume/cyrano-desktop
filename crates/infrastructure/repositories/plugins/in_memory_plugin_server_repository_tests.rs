use super::*;
use cyrano_domain::entities::ServerState;
use uuid::Uuid;

const PLUGIN: PluginId = PluginId(Uuid::from_u128(1));

fn server(connected: bool) -> PluginServer {
    PluginServer {
        plugin_id: PLUGIN,
        state: ServerState {
            connected,
            ..ServerState::default()
        },
    }
}

#[tokio::test]
async fn the_last_state_of_a_server_is_the_one_kept() {
    let servers = InMemoryPluginServerRepository::new();
    assert_eq!(servers.get(PLUGIN).await, Ok(None));

    servers.save(&server(false)).await.unwrap();
    servers.save(&server(true)).await.unwrap();

    assert_eq!(servers.get(PLUGIN).await, Ok(Some(server(true))));
    assert_eq!(servers.list().await, Ok(vec![server(true)]));
}

#[tokio::test]
async fn only_who_deletes_a_server_is_told_that_it_was_there() {
    let servers = InMemoryPluginServerRepository::new();
    servers.save(&server(true)).await.unwrap();

    assert_eq!(servers.delete(PLUGIN).await, Ok(true));
    assert_eq!(servers.delete(PLUGIN).await, Ok(false));
}
