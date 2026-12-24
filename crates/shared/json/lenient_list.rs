use crate::json::Lenient;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use std::ops::Deref;

/// A list each of whose items is read like a [`Lenient`] field: a malformed one keeps its place
/// as `T::default()` and the others are not lost. Anything that is not a list reads as empty.
#[derive(Debug, Clone, PartialEq)]
pub struct LenientList<T>(Option<Vec<T>>);

impl<T> LenientList<T> {
    /// The items, or `None` when there was no list at all.
    pub fn listed(&self) -> Option<&[T]> {
        self.0.as_deref()
    }
}

impl<T> Default for LenientList<T> {
    fn default() -> Self {
        Self(None)
    }
}

impl<'de, T: DeserializeOwned + Default> Deserialize<'de> for LenientList<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        let items = value.as_array();
        Ok(Self(items.map(|items| items.iter().map(Lenient::read).collect())))
    }
}

impl<T> Deref for LenientList<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        self.listed().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn read(value: Value) -> LenientList<Option<String>> {
        LenientList::deserialize(value).unwrap()
    }

    #[test]
    fn a_malformed_item_keeps_its_place_and_the_others() {
        let list = read(json!(["a", 1, null, "b"]));
        assert_eq!(*list, [Some("a".into()), None, None, Some("b".into())]);
    }

    #[test]
    fn tells_an_empty_list_from_none() {
        assert_eq!(read(json!([])).listed(), Some(&[][..]));
        for value in [json!(null), json!("a"), json!({"0": "a"})] {
            assert_eq!(read(value.clone()).listed(), None, "{value}");
        }
    }
}
