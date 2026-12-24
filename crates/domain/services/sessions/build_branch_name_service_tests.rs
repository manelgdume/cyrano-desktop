use super::*;

fn branch(title: &str) -> String {
    let service = BuildBranchNameService::new();
    service.execute(BuildBranchNameServiceRequest { title }).branch
}

#[test]
fn it_is_the_title_as_a_slug() {
    for (title, expected) in [
        ("Fix session refresh race!", "agent/fix-session-refresh-race"),
        ("  Migrate to React 19  ", "agent/migrate-to-react-19"),
    ] {
        let branch = branch(title);

        assert_eq!(branch, expected, "{title}");
    }
}

#[test]
fn a_title_with_no_usable_characters_gives_a_generic_name() {
    let branch = branch("¡¿?!");

    assert_eq!(branch, "agent/task");
}

#[test]
fn a_long_title_is_cut() {
    let title = "a ".repeat(100);

    let branch = branch(&title);

    assert_eq!(branch, format!("agent/{}a", "a-".repeat(MAX_SLUG / 2 - 1)));
}
