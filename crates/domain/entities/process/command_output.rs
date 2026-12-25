use crate::value_objects::CommandState;

/// What a background command printed since it was last read, and where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutput {
    pub command: String,
    pub text: String,
    /// It printed more than is kept: this is only the end.
    pub is_cut: bool,
    pub state: CommandState,
}

impl CommandOutput {
    /// What the model reads about it. `number` is how it calls the command.
    pub fn report(&self, number: u32) -> String {
        let state = match self.state {
            CommandState::Running => format!("[command {number} is running]"),
            CommandState::Ended {
                exit_code: Some(code),
            } => {
                format!("[command {number} ended with exit code {code}]")
            }
            CommandState::Ended { exit_code: None } => format!("[command {number} was stopped]"),
        };
        let text = match self.text.trim_end() {
            "" => "(no new output)",
            text => text,
        };
        let cut = if self.is_cut {
            "[earlier output left out]\n"
        } else {
            ""
        };
        format!("{cut}{text}\n{state}")
    }

    pub fn exit_code(&self) -> Option<i32> {
        match self.state {
            CommandState::Running => None,
            CommandState::Ended { exit_code } => exit_code,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_model_reads_what_is_new_and_where_the_command_is() {
        let ended = |exit_code| CommandState::Ended { exit_code };
        for (text, is_cut, state, expected) in [
            (
                "ready\n",
                false,
                CommandState::Running,
                "ready\n[command 2 is running]",
            ),
            (
                "",
                false,
                CommandState::Running,
                "(no new output)\n[command 2 is running]",
            ),
            (
                "late",
                true,
                ended(Some(1)),
                "[earlier output left out]\nlate\n[command 2 ended with exit code 1]",
            ),
            ("bye", false, ended(None), "bye\n[command 2 was stopped]"),
        ] {
            let output = CommandOutput {
                command: "pnpm dev".into(),
                text: text.into(),
                is_cut,
                state,
            };

            assert_eq!(output.report(2), expected);
        }
    }
}
