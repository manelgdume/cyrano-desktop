use super::*;

#[test]
fn it_stops_at_100_and_is_0_without_a_window() {
    for (tokens, window, expected) in [(50, 200, 25), (2, 3, 66), (500, 200, 100), (5, 0, 0)] {
        let percent = CalculateContextPercentService::new()
            .execute(CalculateContextPercentServiceRequest { tokens, window })
            .percent;

        assert_eq!(percent, expected, "{tokens} of {window}");
    }
}
