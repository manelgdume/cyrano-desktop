use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum RoleResponse {
    User,
    Assistant,
}
