use cyrano_domain::value_objects::DeltaKind;

#[derive(Debug, Clone, Copy, serde::Serialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum DeltaKindResponse {
    Text,
    Thinking,
}

impl From<DeltaKind> for DeltaKindResponse {
    fn from(kind: DeltaKind) -> Self {
        match kind {
            DeltaKind::Text => Self::Text,
            DeltaKind::Thinking => Self::Thinking,
        }
    }
}
