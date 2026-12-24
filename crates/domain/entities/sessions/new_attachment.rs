/// A file on its way into a prompt, before it is checked and stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewAttachment {
    pub name: String,
    pub data: Vec<u8>,
}
