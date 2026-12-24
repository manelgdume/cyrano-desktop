use super::*;

#[test]
fn gdi_gets_the_blue_first() {
    let color = Color(0x112233);

    assert_eq!(color.for_gdi(), 0x332211);
}

#[test]
fn a_faded_color_goes_towards_the_background() {
    for (percent, expected) in [
        (100, Color::PRIMARY),
        (50, Color(0x7a7a7a)),
        (0, Color::BACKGROUND),
    ] {
        assert_eq!(Color::PRIMARY.faded(percent), expected);
    }
}
