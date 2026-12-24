use serde::Serialize;
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GetAppInfoUseCaseResponse {
    pub name: String,
    pub version: String,
    pub license: String,
}
