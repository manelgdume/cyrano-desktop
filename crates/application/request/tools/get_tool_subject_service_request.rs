use serde_json::Value;

#[derive(Debug, Clone, Copy)]
pub struct GetToolSubjectServiceRequest<'a> {
    pub name: &'a str,
    pub input: &'a Value,
}
