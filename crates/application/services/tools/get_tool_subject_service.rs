use crate::request::GetToolSubjectServiceRequest;
use crate::response::GetToolSubjectServiceResponse;
use cyrano_domain::value_objects::BuiltinTool;
use serde_json::Value;

/// What the PermissionCard shows and a rule matches: the command, or the path.
#[derive(Debug, Default, Clone, Copy)]
pub struct GetToolSubjectService;

impl GetToolSubjectService {
    pub fn new() -> Self {
        Self
    }

    pub fn execute(&self, request: GetToolSubjectServiceRequest<'_>) -> GetToolSubjectServiceResponse {
        let GetToolSubjectServiceRequest { name, input } = request;
        let argument = |key: &str| {
            input
                .get(key)
                .and_then(Value::as_str)
                .filter(|text| !text.is_empty())
        };
        let subject = match BuiltinTool::parse(name) {
            Some(BuiltinTool::Bash) => argument("command").unwrap_or_default(),
            _ => argument("path").unwrap_or(name),
        };
        GetToolSubjectServiceResponse {
            subject: subject.to_string(),
        }
    }
}

#[cfg(test)]
#[path = "get_tool_subject_service_tests.rs"]
mod tests;
