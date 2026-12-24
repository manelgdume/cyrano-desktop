use super::*;

#[test]
fn a_tool_that_is_not_built_in_is_a_plugins() {
    for (name, expected) in [
        ("read_file", ToolKind::Read),
        ("list_dir", ToolKind::List),
        ("glob", ToolKind::Search),
        ("grep", ToolKind::Search),
        ("edit_file", ToolKind::Edit),
        ("write_file", ToolKind::Write),
        ("bash", ToolKind::Bash),
        ("present_plan", ToolKind::Plan),
        ("mcp__github__search", ToolKind::Mcp),
    ] {
        let service = GetToolKindService::new();

        let response = service.execute(GetToolKindServiceRequest { name });

        assert_eq!(response.kind, expected, "{name}");
    }
}
