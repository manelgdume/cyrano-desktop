use crate::entities::Message;

pub struct WriteTranscriptServiceRequest<'a> {
    pub messages: &'a [Message],
    pub max_chars: usize,
}
