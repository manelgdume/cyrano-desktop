use super::*;

#[test]
fn reads_arguments_as_json() {
    assert_eq!(
        ToolInput::from_arguments("{\"path\": \"a\"}"),
        json!({"path": "a"})
    );
}

#[test]
fn blank_arguments_are_an_empty_object() {
    for blank in ["", " \n"] {
        assert_eq!(ToolInput::from_arguments(blank), json!({}), "{blank:?}");
    }
}

#[test]
fn invalid_json_is_kept_for_the_tool_to_report() {
    assert_eq!(
        ToolInput::from_arguments("{\"path\": "),
        json!({"__invalid_json": "{\"path\": "})
    );
}
