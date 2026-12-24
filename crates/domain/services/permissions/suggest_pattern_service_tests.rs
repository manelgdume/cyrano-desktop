use super::*;

#[test]
fn it_is_the_command_without_its_arguments() {
    for (kind, subject, expected) in [
        (ToolKind::Bash, "cargo test --all", Some("cargo test")),
        (ToolKind::Bash, "ls -la", Some("ls")),
        (ToolKind::Bash, "cat ./x", Some("cat")),
        (ToolKind::Bash, "pnpm test:e2e", Some("pnpm test:e2e")),
        (ToolKind::Bash, "make", Some("make")),
        (ToolKind::Bash, "  ", None),
        (ToolKind::Edit, "x", None),
    ] {
        let pattern = SuggestPatternService::new()
            .execute(SuggestPatternServiceRequest { kind, subject })
            .pattern;

        assert_eq!(pattern.as_deref(), expected, "{kind:?} {subject}");
    }
}
