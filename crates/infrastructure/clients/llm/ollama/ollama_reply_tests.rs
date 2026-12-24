use super::*;
use cyrano_domain::value_objects::Block;
use cyrano_shared::json::Lenient;

#[test]
fn blank_arguments_are_no_arguments() {
    let ignore = |_| {};
    let mut reply = OllamaReply::new(&ignore);
    let call = json!({"function": {"name": "list_dir", "arguments": ""}});

    reply.read_call(&Lenient::read(&call));

    let blocks = reply.finish("m".into()).blocks;
    assert!(matches!(&blocks[0], Block::ToolUse { input, .. } if *input == json!({})));
}

#[test]
fn what_ollama_had_in_its_cache_is_counted_once() {
    let mut reply = OllamaReply::new(&|_| {});

    reply.read(Lenient::read(&json!({
        "done": true, "prompt_eval_count": 50, "prompt_eval_cached_count": 45, "eval_count": 2,
    })));
    let turn = reply.finish("gemma4".into());

    assert_eq!(turn.usage, Usage::from_prompt(50, 45, 0, 2));
    assert_eq!((turn.usage.input_tokens, turn.usage.context_tokens()), (5, 52));
}
