use super::*;
use serde_json::json;

#[test]
fn it_is_the_command_the_path_or_else_the_tool() {
    for (name, input, expected) in [
        ("bash", json!({"command": "make", "path": "x"}), "make"),
        ("bash", json!({}), ""),
        ("edit_file", json!({"path": "src/a.rs"}), "src/a.rs"),
        ("list_dir", json!({"path": ""}), "list_dir"),
        ("grep", json!({"pattern": "x"}), "grep"),
        ("mcp__github__search", json!({"path": 7}), "mcp__github__search"),
    ] {
        let service = GetToolSubjectService::new();

        let response = service.execute(GetToolSubjectServiceRequest { name, input: &input });

        assert_eq!(response.subject, expected, "{name} {input}");
    }
}
