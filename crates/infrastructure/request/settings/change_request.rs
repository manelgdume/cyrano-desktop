use cyrano_domain::value_objects::Change;
use serde::Deserialize;

/// What an update does to a value that can also be unset. Leaving the field out keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ChangeRequest<T> {
    /// Back to the default.
    Reset,
    Set {
        value: T,
    },
}

impl<T> ChangeRequest<T> {
    pub fn into_change(request: Option<Self>) -> Change<T> {
        match request {
            None => Change::Keep,
            Some(Self::Reset) => Change::Reset,
            Some(Self::Set { value }) => Change::Set(value),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_change_is_left_out_reset_or_set_to_a_value() {
        for (wire, expected) in [
            (json!(null), Change::Keep),
            (json!({"type": "reset"}), Change::Reset),
            (json!({"type": "set", "value": 7}), Change::Set(7)),
        ] {
            let request = serde_json::from_value(wire.clone()).unwrap();
            assert_eq!(ChangeRequest::<u32>::into_change(request), expected, "{wire}");
        }
    }
}
