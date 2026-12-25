use crate::entities::Message;
use crate::request::DropCompactedMessagesServiceRequest;
use crate::response::DropCompactedMessagesServiceResponse;
use crate::value_objects::{Block, Role};

/// The part of a conversation that its model reads. One that was compacted starts at its last
/// summary, with the prompt the agent was working on as the user wrote it.
#[derive(Debug, Default, Clone, Copy)]
pub struct DropCompactedMessagesService;

impl DropCompactedMessagesService {
    pub fn new() -> Self {
        Self
    }

    pub fn execute(
        &self,
        request: DropCompactedMessagesServiceRequest,
    ) -> DropCompactedMessagesServiceResponse {
        let DropCompactedMessagesServiceRequest { mut history } = request;
        let last = history
            .iter()
            .rposition(|message| message.summary().is_some())
            .and_then(|position| Some((position, Self::start(&history, position)?)));
        if let Some((position, start)) = last {
            history.splice(..=position, [start]);
        }
        DropCompactedMessagesServiceResponse { history }
    }

    /// The message that takes the place of those up to `position`, where the summary is.
    fn start(history: &[Message], position: usize) -> Option<Message> {
        let compaction = &history[position];
        let summary = compaction.summary()?;
        let mut blocks = vec![Block::Text {
            text: format!(
                "The conversation so far got too long, and this summary takes its place:\n\n\
                 <summary>\n{summary}\n</summary>\n\n\
                 Go on with the work from here. The files are as the summary says: read again what \
                 you need. This is the last message of the user, which the summary covers too:"
            ),
        }];
        if let Some(prompt) = history[..position].iter().rfind(|message| message.is_prompt()) {
            blocks.extend(prompt.blocks.iter().cloned());
        }
        Some(Message {
            role: Role::User,
            blocks,
            model: None,
            ..compaction.clone()
        })
    }
}

#[cfg(test)]
#[path = "drop_compacted_messages_service_tests.rs"]
mod tests;
