use super::*;
use cyrano_domain::value_objects::{McpTransport, PluginSpec};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

fn plugin(number: u32) -> Plugin {
    let transport = McpTransport::Stdio {
        command: "npx".into(),
        args: vec!["server".into()],
        env: vec![("PORT".into(), "1".into())],
        secrets: vec!["TOKEN".into()],
    };
    Plugin::new(
        PluginId(Uuid::from_u128(number.into())),
        "GitHub",
        "Issues",
        PluginSpec::Mcp { transport },
        Some("github".into()),
        OffsetDateTime::UNIX_EPOCH + Duration::milliseconds(number.into()),
    )
    .unwrap()
}

#[tokio::test]
async fn a_plugin_is_updated_when_saved_again_and_stays_until_it_is_deleted() {
    let database = Arc::new(SqliteClient::open_in_memory().await.unwrap());
    let plugins = SqlitePluginRepository::new(SqlitePluginRepositoryDeps { database });
    let off = Plugin {
        enabled: false,
        ..plugin(1)
    };

    plugins.save(&plugin(2)).await.unwrap();
    plugins.save(&plugin(1)).await.unwrap();
    assert_eq!(plugins.list().await, Ok(vec![plugin(1), plugin(2)]));

    plugins.save(&off).await.unwrap();
    assert_eq!(plugins.list().await, Ok(vec![off, plugin(2)]));

    plugins.delete(plugin(1).id).await.unwrap();
    assert_eq!(plugins.list().await, Ok(vec![plugin(2)]));
}
