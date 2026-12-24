use super::*;
use crate::value_objects::Effort;

#[test]
fn a_level_the_model_does_not_take_steps_down_to_one_it_does() {
    let three = [Effort::Low, Effort::Medium, Effort::High];

    for (wanted, supported, expected) in [
        (Effort::Max, &three[..], Effort::High),
        (Effort::Medium, &three, Effort::Medium),
        (
            Effort::XHigh,
            &[Effort::Low, Effort::High, Effort::Max],
            Effort::High,
        ),
        (Effort::Low, &[Effort::High], Effort::High),
        (Effort::Max, &[], Effort::Max),
    ] {
        let effort = ClampEffortService::new()
            .execute(ClampEffortServiceRequest { wanted, supported })
            .effort;

        assert_eq!(effort, expected, "{wanted:?} of {supported:?}");
    }
}
