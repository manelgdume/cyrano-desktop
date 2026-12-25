/// What a reply of the model is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplyUse {
    /// The next message of the conversation, which the user sees as it is written.
    Conversation,
    /// The summary that takes the place of the conversation so far.
    Summary,
}
