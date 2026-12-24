use super::*;

#[test]
fn a_character_is_never_cut_in_half() {
    let euro = "€".as_bytes();
    let mut output = PtyOutput::default();

    assert_eq!(
        output.take_text(&["héllo".as_bytes(), &euro[..2]].concat()),
        "héllo"
    );
    assert_eq!(output.take_text(&euro[2..]), "€");
}

#[test]
fn bytes_that_make_no_sense_are_replaced() {
    assert_eq!(PtyOutput::default().take_text(b"a\xffb"), "a\u{fffd}b");
}
