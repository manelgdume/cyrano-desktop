use super::*;

#[test]
fn a_control_is_told_by_its_class_style_and_number() {
    for (class, style, id, expected) in [
        ("#32770", 0, 0, Control::Dialog),
        ("Button", 0, NEXT, Control::PrimaryButton),
        ("Button", 0, 2, Control::OutlineButton),
        ("BUTTON", BS_AUTOCHECKBOX as u32, 1203, Control::Check),
        ("Button", BS_AUTORADIOBUTTON as u32, 1204, Control::Radio),
        ("Button", BS_GROUPBOX as u32, 1020, Control::Group),
        ("Edit", 0, 1019, Control::Field),
        ("msctls_progress32", 0, 1004, Control::Progress),
        ("SysListView32", 0, 1016, Control::List),
        ("Static", SS_ETCHEDHORZ, 1035, Control::Line),
        ("Static", WS_DISABLED, 1200, Control::FaintText),
        ("Static", 0, 1256, Control::FaintText),
        ("Static", 0, 1006, Control::Text),
    ] {
        assert_eq!(Control::from_parts(class, style, id), expected, "{class} {id}");
    }
}
