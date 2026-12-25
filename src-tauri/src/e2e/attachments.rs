//! Files attached to a prompt.

use super::setup::Setup;
use base64::prelude::{Engine, BASE64_STANDARD};
use serde_json::{json, Value};

const RED_SQUARE: &str = "iVBORw0KGgoAAAANSUhEUgAAAQAAAAEAAQMAAABmvDolAAAAA1BMVEXmFBQ+YZLgAAAAH0lEQVR42u3BAQ0AAADCoPdPbQ43oAAAAAAAAAAAvg0hAAABYOSdlwAAAABJRU5ErkJggg==";
/// "The code word is bramble."
const CODE_WORD: &str = "VGhlIGNvZGUgd29yZCBpcyBicmFtYmxlLg==";

/// Sends a prompt with one file, waits for the reply, and gives the attachment.
fn send_file(setup: &Setup, session_id: &str, text: &str, name: &str, data: &str) -> Value {
    let request = json!({
        "sessionId": session_id,
        "text": text,
        "attachments": [{ "name": name, "data": data }],
    });
    let sent = setup.call("send_message_command", request);
    setup.wait_until_idle(session_id);
    sent["message"]["blocks"][0]["attachment"].clone()
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn the_text_of_an_attached_file_reaches_the_model() {
    let setup = Setup::new();
    let session_id = setup.start_agent();

    let question = "Without using any tool: what is the code word in the attached file?";
    send_file(&setup, &session_id, question, "notes.md", CODE_WORD);

    let reply = setup.last_reply(&session_id).to_lowercase();
    assert!(reply.contains("bramble"), "{reply}");
}

#[test]
#[ignore = "needs a local model that sees pictures (Ollama)"]
fn an_attached_picture_reaches_the_model() {
    let setup = Setup::new();
    setup.update_settings(json!({ "defaultModel": { "type": "set", "value": Setup::picture_model() } }));
    let session_id = setup.start_agent();

    let question = "Without using any tool, answer in one word: which colour fills the picture?";
    send_file(&setup, &session_id, question, "square.png", RED_SQUARE);

    let reply = setup.last_reply(&session_id).to_lowercase();
    let mut words = reply.split(|character: char| !character.is_alphabetic());
    assert!(words.any(|word| word == "red"), "{reply}");
}

#[test]
#[ignore = "needs a local model that sees pictures (Ollama)"]
fn the_agent_sees_a_picture_of_the_project() {
    let setup = Setup::new();
    let picture = BASE64_STANDARD.decode(RED_SQUARE).unwrap();
    std::fs::write(setup.root.join("square.png"), picture).unwrap();
    setup.git(&["add", "."]);
    setup.git(&["commit", "-q", "-m", "Add a picture"]);
    setup.update_settings(json!({ "defaultModel": { "type": "set", "value": Setup::picture_model() } }));
    let session_id = setup.start_agent();

    let question = "Open square.png with read_file and answer in one word: which colour fills it?";
    setup.send(&session_id, question);
    setup.wait_until_idle(&session_id);

    let reply = setup.last_reply(&session_id).to_lowercase();
    assert!(reply.contains("red"), "{}", setup.transcript(&session_id));
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn an_attached_picture_is_kept_as_it_was_sent() {
    let setup = Setup::new();
    let session_id = setup.start_agent();
    let picture = send_file(&setup, &session_id, "Just say ok.", "square.png", RED_SQUARE);

    let kept = setup.call(
        "get_attachment_command",
        json!({ "sessionId": session_id, "attachmentId": picture["id"] }),
    );

    assert_eq!(picture["mediaType"], "image/png");
    assert_eq!(kept["data"], RED_SQUARE);
}

#[test]
#[ignore = "needs a local model (Ollama)"]
fn deleting_a_session_deletes_its_attachments() {
    let setup = Setup::new();
    let session_id = setup.start_agent();
    send_file(&setup, &session_id, "Just say ok.", "notes.md", CODE_WORD);
    let attachments = setup.data_dir.join("attachments").join(&session_id);
    assert!(attachments.exists());

    setup.call("delete_session_command", json!({ "sessionId": session_id }));

    assert!(!attachments.exists());
}
