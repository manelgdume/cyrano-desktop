use crate::entities::Skill;
use async_trait::async_trait;

/// The skills the agents have: those of the plugins that are on.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ListSkills: Send + Sync {
    async fn execute(&self) -> Vec<Skill>;
}
