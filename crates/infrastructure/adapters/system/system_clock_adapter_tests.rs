use super::*;
use time::UtcOffset;

#[test]
fn the_time_is_in_utc_and_goes_on() {
    let clock = SystemClockAdapter::new();

    let first = CurrentTime::execute(&clock);
    let second = CurrentTime::execute(&clock);

    assert_eq!(first.offset(), UtcOffset::UTC);
    assert!(first <= second);
}

#[tokio::test]
async fn it_waits_as_long_as_it_is_asked() {
    let wait = Duration::from_millis(20);
    let start = std::time::Instant::now();

    WaitFor::execute(&SystemClockAdapter::new(), wait).await;

    assert!(start.elapsed() >= wait);
}
