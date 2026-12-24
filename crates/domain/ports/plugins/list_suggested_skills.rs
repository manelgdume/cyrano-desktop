use crate::entities::SuggestedSkill;

/// The skills of public repositories that the app suggests.
#[cfg_attr(feature = "mocks", mockall::automock)]
pub trait ListSuggestedSkills: Send + Sync {
    fn execute(&self) -> Vec<SuggestedSkill>;
}
