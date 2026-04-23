use std::collections::HashMap;
use std::ops::Deref;

use serde::de::{DeserializeOwned, Error as DeError};
use serde::{Deserialize, Deserializer};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    raw: Option<Value>,
}

impl Field {
    pub fn missing() -> Self {
        Self { raw: None }
    }

    pub fn new(raw: Value) -> Self {
        Self { raw: Some(raw) }
    }

    pub fn valid(&self) -> bool {
        self.raw.is_some()
    }

    pub fn value(&self) -> Option<&Value> {
        self.raw.as_ref()
    }

    pub fn raw_json(&self) -> Option<String> {
        self.raw
            .as_ref()
            .and_then(|value| serde_json::to_string(value).ok())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResponseJson<T> {
    pub value: T,
    fields: HashMap<String, Field>,
    raw: String,
}

impl<T> ResponseJson<T> {
    pub fn raw_json(&self) -> &str {
        &self.raw
    }

    pub fn field(&self, name: &str) -> Field {
        self.fields
            .get(name)
            .cloned()
            .unwrap_or_else(Field::missing)
    }

    pub fn fields(&self) -> &HashMap<String, Field> {
        &self.fields
    }

    pub fn into_inner(self) -> T {
        self.value
    }
}

impl<T> Deref for ResponseJson<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<'de, T> Deserialize<'de> for ResponseJson<T>
where
    T: DeserializeOwned,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw_value = Value::deserialize(deserializer)?;
        let raw = serde_json::to_string(&raw_value).map_err(D::Error::custom)?;
        let fields = match &raw_value {
            Value::Object(object) => object
                .iter()
                .map(|(key, value)| (key.clone(), Field::new(value.clone())))
                .collect(),
            _ => HashMap::new(),
        };
        let value = T::deserialize(raw_value).map_err(D::Error::custom)?;

        Ok(Self { value, fields, raw })
    }
}
