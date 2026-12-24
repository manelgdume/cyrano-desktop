use crate::entities::ProjectId;
use crate::exceptions::ProjectError;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

/// A local folder (usually a git repository) the agents work on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    pub id: ProjectId,
    pub name: String,
    pub root_path: String,
    pub created_at: OffsetDateTime,
}

impl Project {
    pub fn new(
        id: ProjectId,
        name: impl Into<String>,
        root_path: impl Into<String>,
        created_at: OffsetDateTime,
    ) -> Result<Self, ProjectError> {
        let name = name.into().trim().to_string();
        let root_path = root_path.into().trim().to_string();
        if name.is_empty() {
            return Err(ProjectError::InvalidValue {
                field: "project.name",
                reason: "must not be empty".into(),
            });
        }
        if root_path.is_empty() {
            return Err(ProjectError::InvalidValue {
                field: "project.root_path",
                reason: "must not be empty".into(),
            });
        }
        Ok(Self {
            id,
            name,
            root_path,
            created_at,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn rejects_empty_name() {
        let result = Project::new(ProjectId(Uuid::nil()), "  ", "/x", OffsetDateTime::UNIX_EPOCH);

        assert!(matches!(
            result,
            Err(ProjectError::InvalidValue {
                field: "project.name",
                ..
            })
        ));
    }
}
