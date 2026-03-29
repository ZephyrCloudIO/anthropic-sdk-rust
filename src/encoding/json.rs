use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::error::Result;

pub fn to_string<T: Serialize>(value: &T) -> Result<String> {
    serde_json::to_string(value).map_err(Into::into)
}

pub fn to_vec<T: Serialize>(value: &T) -> Result<Vec<u8>> {
    serde_json::to_vec(value).map_err(Into::into)
}

pub fn to_value<T: Serialize>(value: &T) -> Result<serde_json::Value> {
    serde_json::to_value(value).map_err(Into::into)
}

pub fn from_str<T: DeserializeOwned>(input: &str) -> Result<T> {
    serde_json::from_str(input).map_err(Into::into)
}

pub fn from_slice<T: DeserializeOwned>(input: &[u8]) -> Result<T> {
    serde_json::from_slice(input).map_err(Into::into)
}

pub fn from_value<T: DeserializeOwned>(value: serde_json::Value) -> Result<T> {
    serde_json::from_value(value).map_err(Into::into)
}

pub fn merge_objects(
    base: &mut serde_json::Map<String, serde_json::Value>,
    patch: serde_json::Map<String, serde_json::Value>,
) {
    for (key, value) in patch {
        base.insert(key, value);
    }
}

#[cfg(test)]
mod tests {
    use serde::{Deserialize, Serialize};

    use super::{from_slice, from_str, from_value, merge_objects, to_string, to_value, to_vec};

    #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
    struct Payload {
        id: u64,
        name: String,
    }

    #[test]
    fn round_trip_string_and_bytes() {
        let payload = Payload {
            id: 7,
            name: "anthropic".to_string(),
        };

        let json = to_string(&payload).expect("to_string");
        assert_eq!(json, r#"{"id":7,"name":"anthropic"}"#);

        let bytes = to_vec(&payload).expect("to_vec");
        let decoded_from_slice: Payload = from_slice(&bytes).expect("from_slice");
        let decoded_from_str: Payload = from_str(&json).expect("from_str");

        assert_eq!(decoded_from_slice, payload);
        assert_eq!(decoded_from_str, payload);
    }

    #[test]
    fn to_from_value_and_merge() {
        let payload = Payload {
            id: 1,
            name: "a".to_string(),
        };
        let value = to_value(&payload).expect("to_value");
        let decoded: Payload = from_value(value).expect("from_value");
        assert_eq!(decoded, payload);

        let mut base = serde_json::Map::new();
        base.insert("a".to_string(), serde_json::json!(1));

        let mut patch = serde_json::Map::new();
        patch.insert("b".to_string(), serde_json::json!(2));
        patch.insert("a".to_string(), serde_json::json!(3));

        merge_objects(&mut base, patch);
        assert_eq!(base.get("a"), Some(&serde_json::json!(3)));
        assert_eq!(base.get("b"), Some(&serde_json::json!(2)));
    }
}
