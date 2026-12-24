use super::*;
use time::{Duration, OffsetDateTime};

fn fetched(second: i64) -> CachedModels {
    CachedModels {
        fetched_at: OffsetDateTime::UNIX_EPOCH + Duration::seconds(second),
        models: Vec::new(),
    }
}

#[tokio::test]
async fn the_last_list_saved_stays_until_it_is_deleted() {
    let cached = InMemoryCachedModelsRepository::new();

    assert_eq!(cached.get().await, Ok(None));
    cached.save(&fetched(1)).await.unwrap();
    cached.save(&fetched(2)).await.unwrap();
    assert_eq!(cached.get().await, Ok(Some(fetched(2))));

    cached.delete().await.unwrap();
    assert_eq!(cached.get().await, Ok(None));
}
