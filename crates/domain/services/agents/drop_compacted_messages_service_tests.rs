use super::*;
use crate::entities::{MessageId, SessionId};
use time::OffsetDateTime;
use uuid::Uuid;

fn message(role: Role, block: Block) -> Message {
    Message {
        id: MessageId(Uuid::nil()),
        session_id: SessionId(Uuid::nil()),
        role,
        blocks: vec![block],
        model: None,
        usage: None,
        provider_state: None,
        created_at: OffsetDateTime::UNIX_EPOCH,
    }
}

fn text(role: Role, text: &str) -> Message {
    message(role, Block::Text { text: text.into() })
}

fn compaction(summary: &str) -> Message {
    let summary = summary.into();
    message(Role::Assistant, Block::Compaction { summary })
}

fn read_by_the_model(history: Vec<Message>) -> Vec<Message> {
    let request = DropCompactedMessagesServiceRequest { history };
    DropCompactedMessagesService::new().execute(request).history
}

#[test]
fn a_conversation_that_was_not_compacted_stays_whole() {
    let history = vec![text(Role::User, "Hi"), text(Role::Assistant, "Hello")];

    assert_eq!(read_by_the_model(history.clone()), history);
}

#[test]
fn it_starts_at_the_last_summary_and_the_prompt_it_worked_on() {
    let later = text(Role::Assistant, "Done.");

    let history = read_by_the_model(vec![
        text(Role::User, "The first prompt"),
        compaction("The first summary"),
        text(Role::User, "Fix the login"),
        text(Role::Assistant, "On it."),
        compaction("The login is half done"),
        later.clone(),
    ]);

    assert_eq!(history.len(), 2);
    let start = &history[0];
    assert_eq!(start.role, Role::User);
    assert!(start
        .text()
        .contains("<summary>\nThe login is half done\n</summary>"));
    assert!(start.text().ends_with("Fix the login"));
    assert!(!start.text().contains("first"));
    assert_eq!(history[1], later);
}
