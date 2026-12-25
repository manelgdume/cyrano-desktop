/// Ends every background command, when the app closes.
#[cfg_attr(feature = "mocks", mockall::automock)]
pub trait StopAllCommands: Send + Sync {
    fn execute(&self);
}
