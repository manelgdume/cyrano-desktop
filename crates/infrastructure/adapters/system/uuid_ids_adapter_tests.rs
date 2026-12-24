use super::*;

#[test]
fn ids_are_time_ordered() {
    let ids = UuidIdsAdapter::new();

    let first = ids.execute();
    let second = ids.execute();

    assert!(first < second);
}
