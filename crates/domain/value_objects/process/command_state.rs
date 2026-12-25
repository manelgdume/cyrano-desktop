/// Where a background command is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandState {
    Running,
    /// Without a code when it was killed.
    Ended {
        exit_code: Option<i32>,
    },
}
