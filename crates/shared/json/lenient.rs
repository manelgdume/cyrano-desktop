use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use std::ops::Deref;

/// A field read as `T` when it fits and as `T::default()` when it is null or of another type,
/// so one odd field never loses the rest of a reply. Containers take `#[serde(default)]` for
/// the missing ones. `T` is a scalar, a map or a struct: an array reads as the default.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Lenient<T>(pub T);

impl<T: DeserializeOwned + Default> Lenient<T> {
    pub fn read(value: &Value) -> T {
        // Serde would also fill a struct from an array, in the order of its fields.
        if value.is_array() {
            return T::default();
        }
        T::deserialize(value).unwrap_or_default()
    }

    /// For `deserialize_with`: `Some` whenever the key is there, even when it is null.
    pub fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<T>, D::Error> {
        Self::deserialize(deserializer).map(|field| Some(field.0))
    }
}

impl<'de, T: DeserializeOwned + Default> Deserialize<'de> for Lenient<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Value::deserialize(deserializer).map(|value| Self(Self::read(&value)))
    }
}

impl<T> Deref for Lenient<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[derive(Debug, Default, PartialEq, Deserialize)]
    #[serde(default)]
    struct Reply {
        text: Lenient<String>,
        tokens: Lenient<Option<u64>>,
        #[serde(deserialize_with = "Lenient::present")]
        call: Option<Call>,
    }

    #[derive(Debug, Default, PartialEq, Deserialize)]
    #[serde(default)]
    struct Call {
        name: Lenient<String>,
    }

    #[test]
    fn an_odd_field_does_not_lose_the_others() {
        let reply: Reply = Lenient::read(&json!({"text": "hi", "tokens": 1.5, "more": {}}));
        assert_eq!((reply.text.as_str(), *reply.tokens), ("hi", None));
        let reply: Reply = Lenient::read(&json!({"text": null, "tokens": 7}));
        assert_eq!((reply.text.as_str(), *reply.tokens), ("", Some(7)));
    }

    #[test]
    fn what_is_not_an_object_reads_as_an_empty_one() {
        for value in [json!(null), json!("hi"), json!(["hi", 7]), json!({})] {
            assert_eq!(Lenient::<Reply>::read(&value), Reply::default(), "{value}");
        }
    }

    #[test]
    fn a_null_field_can_still_count_as_present() {
        let call = |value| Lenient::<Reply>::read(&value).call;
        assert_eq!(call(json!({})), None);
        assert_eq!(call(json!({"call": null})), Some(Call::default()));
        assert_eq!(call(json!({"call": {"name": 1}})), Some(Call::default()));
    }
}
