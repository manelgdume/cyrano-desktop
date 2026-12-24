use crate::value_objects::{SubagentAccess, ToolArguments};
use serde_json::Value;

/// What an agent asks a subagent to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubagentTask {
    /// A few words for the user.
    pub title: String,
    /// All the subagent is told.
    pub prompt: String,
    pub access: SubagentAccess,
}

impl SubagentTask {
    /// Reads the input of a call. `Err` holds the message the model gets back.
    pub fn parse(input: &Value) -> Result<Self, String> {
        let arguments = ToolArguments::new(input);
        let filled = |key: &str| {
            arguments
                .required_str(key)
                .map(str::trim)
                .and_then(|text| match text {
                    "" => Err(format!("`{key}` is empty.")),
                    _ => Ok(text.to_string()),
                })
        };
        let access = arguments.required_str("access")?;
        Ok(Self {
            title: filled("title")?,
            prompt: filled("task")?,
            access: SubagentAccess::parse(access)
                .ok_or_else(|| format!("`access` is `read` or `edit`, not `{access}`."))?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_task_says_what_to_do_and_with_which_access() {
        for (text, access) in [("read", SubagentAccess::Read), ("edit", SubagentAccess::Edit)] {
            let input = json!({"title": " Find uses ", "task": "Find who calls it.", "access": text});

            let task = SubagentTask::parse(&input);

            let expected = SubagentTask {
                title: "Find uses".into(),
                prompt: "Find who calls it.".into(),
                access,
            };
            assert_eq!(task, Ok(expected), "{text}");
        }
    }

    #[test]
    fn a_task_that_is_not_whole_says_what_is_wrong() {
        for (input, wrong) in [
            (json!({"title": "Find", "task": "Look."}), "`access`"),
            (
                json!({"title": "Find", "task": " ", "access": "read"}),
                "`task` is empty",
            ),
            (json!({"task": "Look.", "access": "read"}), "`title`"),
            (
                json!({"title": "Find", "task": "Look.", "access": "all"}),
                "not `all`",
            ),
        ] {
            let error = SubagentTask::parse(&input).unwrap_err();

            assert!(error.contains(wrong), "{error}");
        }
    }
}
