use serde_json::{json, Value};

/// The JSON object a tool was called with, read one argument at a time. Errors are written
/// for the model.
#[derive(Debug, Clone, Copy)]
pub struct ToolArguments<'a>(&'a Value);

impl<'a> ToolArguments<'a> {
    /// Key the text of a call is kept under when it is not JSON (a reply cut mid-JSON).
    const INVALID_JSON: &'static str = "__invalid_json";

    pub fn new(input: &'a Value) -> Self {
        Self(input)
    }

    /// The input of a call whose arguments are not JSON: kept as they came, for the tool
    /// executor to report to the model.
    pub fn from_invalid_json(text: &str) -> Value {
        json!({ Self::INVALID_JSON: text })
    }

    /// The text the model sent, when it was not JSON.
    pub fn invalid_json(self) -> Option<&'a str> {
        self.0.get(Self::INVALID_JSON).and_then(Value::as_str)
    }

    pub fn required_str(self, key: &str) -> Result<&'a str, String> {
        self.0
            .get(key)
            .and_then(Value::as_str)
            .ok_or_else(|| format!("Missing or invalid `{key}` (string expected)."))
    }

    /// The string, unless it is missing or empty.
    pub fn optional_str(self, key: &str) -> Option<&'a str> {
        self.0.get(key).and_then(Value::as_str).filter(|s| !s.is_empty())
    }

    pub fn optional_u64(self, key: &str) -> Option<u64> {
        self.0.get(key).and_then(Value::as_u64)
    }

    pub fn required_u32(self, key: &str) -> Result<u32, String> {
        self.optional_u64(key)
            .and_then(|number| u32::try_from(number).ok())
            .ok_or_else(|| format!("Missing or invalid `{key}` (integer expected)."))
    }

    pub fn optional_bool(self, key: &str) -> Option<bool> {
        self.0.get(key).and_then(Value::as_bool)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_arguments_and_explains_what_is_missing() {
        let input = json!({ "path": "a.rs", "empty": "", "limit": 5, "all": true });
        let arguments = ToolArguments::new(&input);

        assert_eq!(arguments.required_str("path"), Ok("a.rs"));
        assert!(arguments.required_str("nope").unwrap_err().contains("`nope`"));
        assert_eq!(arguments.optional_str("empty"), None);
        assert_eq!(arguments.optional_u64("limit"), Some(5));
        assert_eq!(arguments.required_u32("limit"), Ok(5));
        assert!(arguments.required_u32("path").unwrap_err().contains("`path`"));
        assert_eq!(arguments.optional_bool("all"), Some(true));
        assert_eq!(arguments.invalid_json(), None);
    }

    #[test]
    fn keeps_the_text_that_was_not_json() {
        let input = ToolArguments::from_invalid_json("{\"path\": ");
        assert_eq!(ToolArguments::new(&input).invalid_json(), Some("{\"path\": "));
    }
}
