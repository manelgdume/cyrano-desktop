use super::*;

#[test]
fn a_tool_goes_as_a_function() {
    let tool = ToolSpec {
        name: "read_file".into(),
        description: "Read a file".into(),
        input_schema: json!({"type": "object"}),
    };

    let definitions = ChatTools::definitions(&[tool]);

    assert_eq!(
        definitions,
        json!([{"type": "function", "function": {
            "name": "read_file", "description": "Read a file", "parameters": {"type": "object"}
        }}])
    );
}
