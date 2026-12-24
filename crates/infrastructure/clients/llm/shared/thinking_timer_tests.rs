use super::*;
use std::time::Duration;

const SECOND: Duration = Duration::from_secs(1);

#[test]
fn a_reply_without_thinking_has_no_duration() {
    let mut timer = ThinkingTimer::start();
    timer.end();
    assert!(!timer.has_thought());
    assert_eq!(timer.duration_ms(), None);
}

#[test]
fn only_the_first_end_after_thinking_counts() {
    let mut timer = ThinkingTimer::start();
    timer.end();
    timer.think();
    timer.pass(SECOND);

    timer.end();
    let duration = timer.duration_ms();
    timer.pass(SECOND);
    timer.end();

    assert!(duration >= Some(1_000));
    assert_eq!(timer.duration_ms(), duration);
}

#[test]
fn thinking_that_never_ends_lasts_as_long_as_the_reply() {
    let mut timer = ThinkingTimer::start();
    timer.think();
    let early = timer.duration_ms();

    timer.pass(SECOND);

    assert!(timer.duration_ms() >= early.map(|early| early + 1_000));
}
