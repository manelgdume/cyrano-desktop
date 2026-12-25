use crate::value_objects::{AgentTaskStatus, ToolArguments};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A step of the agent's work, which the user sees.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentTask {
    pub content: String,
    pub status: AgentTaskStatus,
}

impl AgentTask {
    /// Reads the input of a call. `Err` holds the message the model gets back.
    pub fn parse_list(input: &Value) -> Result<Vec<Self>, String> {
        input
            .get("tasks")
            .and_then(Value::as_array)
            .ok_or("Missing or invalid `tasks` (array expected).")?
            .iter()
            .map(Self::parse)
            .collect()
    }

    fn parse(task: &Value) -> Result<Self, String> {
        let arguments = ToolArguments::new(task);
        let content = arguments.required_str("content")?.trim();
        if content.is_empty() {
            return Err("The `content` of a task is empty.".into());
        }
        let status = arguments.required_str("status")?;
        Ok(Self {
            content: content.into(),
            status: AgentTaskStatus::parse(status)
                .ok_or_else(|| format!("`status` is `pending`, `in_progress` or `done`, not `{status}`."))?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_list_keeps_its_order_and_where_each_task_is() {
        let input = json!({"tasks": [
            {"content": " Read ", "status": "done"},
            {"content": "Fix", "status": "in_progress"},
            {"content": "Test", "status": "pending"},
        ]});

        let tasks = AgentTask::parse_list(&input);

        let task = |content: &str, status| AgentTask {
            content: content.into(),
            status,
        };
        let expected = vec![
            task("Read", AgentTaskStatus::Done),
            task("Fix", AgentTaskStatus::InProgress),
            task("Test", AgentTaskStatus::Pending),
        ];
        assert_eq!(tasks, Ok(expected));
    }

    #[test]
    fn a_list_that_is_not_right_says_what_is_wrong() {
        for (input, wrong) in [
            (json!({}), "`tasks`"),
            (json!({"tasks": [{"status": "done"}]}), "`content`"),
            (json!({"tasks": [{"content": " ", "status": "done"}]}), "is empty"),
            (
                json!({"tasks": [{"content": "Fix", "status": "doing"}]}),
                "not `doing`",
            ),
        ] {
            let error = AgentTask::parse_list(&input).unwrap_err();

            assert!(error.contains(wrong), "{error}");
        }
    }
}
