use super::*;

#[test]
fn the_buttons_lose_the_arrows_of_nsis() {
    for (text, expected) in [("&Next >", "&Next"), ("< &Back", "&Back"), ("Cancel", "Cancel")] {
        assert_eq!(Painter::without_arrows(text), expected);
    }
}

#[test]
fn the_progress_stays_between_nothing_and_all() {
    for (position, low, high, expected) in [
        (50, 0, 100, 0.5),
        (0, 0, 0, 0.0),
        (-5, 0, 100, 0.0),
        (300, 0, 100, 1.0),
    ] {
        assert_eq!(
            Painter::share(position, low, high),
            expected,
            "{position} of {low} to {high}"
        );
    }
}
