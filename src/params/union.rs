use serde::{Deserialize, Serialize};

use super::null::Null;

pub type ApiObject = serde_json::Map<String, serde_json::Value>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ApiUnion<T> {
    Value(T),
    Null(Null),
}

impl<T> ApiUnion<T> {
    pub const fn is_null(&self) -> bool {
        matches!(self, Self::Null(_))
    }
}
