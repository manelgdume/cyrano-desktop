use crate::entities::PluginId;

/// The folder with the files of a skill, for the commands that run them.
#[cfg_attr(feature = "mocks", mockall::automock)]
pub trait LocateSkillFiles: Send + Sync {
    fn execute(&self, id: PluginId) -> String;
}
