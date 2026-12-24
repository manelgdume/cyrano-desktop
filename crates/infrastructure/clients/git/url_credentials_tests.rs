use super::*;

#[test]
fn hides_tokens_and_keeps_the_rest() {
    for (text, shown) in [
        (
            "git clone https://me:secret@host/x.git",
            "git clone https://***@host/x.git",
        ),
        (
            "from 'https://ghp_abc@host/x' and https://host/y",
            "from 'https://***@host/x' and https://host/y",
        ),
        ("ssh://git@host/x", "ssh://git@host/x"),
        ("ssh://git:pw@host/x", "ssh://***@host/x"),
        ("https://host/a@b", "https://host/a@b"),
    ] {
        assert_eq!(UrlCredentials::mask(text), shown, "{text}");
    }
}
