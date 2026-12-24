use super::*;

#[tokio::test]
async fn a_secret_stays_until_it_is_deleted() {
    let secrets = InMemorySecretRepository::new();
    assert_eq!(secrets.get("provider:xai").await, Ok(None));

    secrets.save("provider:xai", "old").await.unwrap();
    secrets.save("provider:xai", "new").await.unwrap();
    assert_eq!(secrets.get("provider:xai").await, Ok(Some("new".into())));

    secrets.delete("provider:xai").await.unwrap();
    secrets.delete("provider:xai").await.unwrap();
    assert_eq!(secrets.get("provider:xai").await, Ok(None));
}
