use super::*;

#[test]
fn renders_content_blocks() {
    for (result, expected) in [
        (
            json!({"content": [{"type": "text", "text": "a"}, {"type": "image", "data": "…"}]}),
            "a\n[image content]",
        ),
        (json!({"structuredContent": {"n": 1}}), "{\"n\":1}"),
    ] {
        assert_eq!(ToolResult::read(&result).content, expected, "{result}");
    }
}

#[test]
fn answers_what_the_server_asks_and_turns_the_rest_down() {
    for (method, expected) in [
        ("ping", json!({"jsonrpc": "2.0", "id": 7, "result": {}})),
        (
            "roots/list",
            json!({"jsonrpc": "2.0", "id": 7, "result": {"roots": []}}),
        ),
        (
            "sampling/createMessage",
            json!({"jsonrpc": "2.0", "id": 7, "error": {"code": -32601, "message": "method not supported"}}),
        ),
    ] {
        assert_eq!(ServerRequest::answer(&json!(7), &json!(method)), expected);
    }
}

#[test]
fn an_error_without_a_message_still_fails() {
    for (response, expected) in [
        (json!({"result": 1}), Ok(json!(1))),
        (
            json!({"error": {"message": "no such tool"}}),
            Err("no such tool".to_string()),
        ),
        (json!({"error": {}}), Err("error".to_string())),
    ] {
        assert_eq!(RpcResponse::outcome(&response), expected, "{response}");
    }
}
