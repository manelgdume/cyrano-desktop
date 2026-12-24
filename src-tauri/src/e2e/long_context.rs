//! A conversation longer than the context Ollama gives a model by default.

use super::setup::Setup;

const OLLAMA_DEFAULT_CONTEXT: u64 = 4_096;

#[test]
#[ignore = "needs a local model (Ollama)"]
fn a_local_model_remembers_the_start_of_a_conversation_longer_than_4k_tokens() {
    let setup = Setup::new();
    let session_id = setup.start_agent();
    let filler: String = (0..6000).map(|index| format!("word{index} ")).collect();
    setup.send(
        &session_id,
        "Remember this code for later: PINEAPPLE-42. Reply only ok, use no tools.",
    );
    setup.wait_until_idle(&session_id);

    let question = "Ignore the words above. What was the code I asked you to remember? Use no tools.";
    setup.send(&session_id, &format!("{filler}\n\n{question}"));
    setup.wait_until_idle(&session_id);

    let context_tokens = setup.last_run(&session_id)["contextTokens"].as_u64().unwrap();
    assert!(context_tokens > OLLAMA_DEFAULT_CONTEXT, "{context_tokens} tokens");
    let reply = setup.last_reply(&session_id);
    assert!(reply.contains("PINEAPPLE-42"), "it lost the start: {reply}");
}
