use super::*;
use time::UtcOffset;

#[test]
fn the_time_is_in_utc_and_goes_on() {
    let clock = SystemClockAdapter::new();

    let first = clock.execute();
    let second = clock.execute();

    assert_eq!(first.offset(), UtcOffset::UTC);
    assert!(first <= second);
}
