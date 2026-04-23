use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Opt<T> {
    #[default]
    Omitted,
    Null,
    Value(T),
}

impl<T> Opt<T> {
    pub const fn is_omitted(&self) -> bool {
        matches!(self, Self::Omitted)
    }

    pub const fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }

    pub const fn as_ref(&self) -> Opt<&T> {
        match self {
            Self::Omitted => Opt::Omitted,
            Self::Null => Opt::Null,
            Self::Value(value) => Opt::Value(value),
        }
    }

    pub fn map<U, F>(self, f: F) -> Opt<U>
    where
        F: FnOnce(T) -> U,
    {
        match self {
            Self::Omitted => Opt::Omitted,
            Self::Null => Opt::Null,
            Self::Value(value) => Opt::Value(f(value)),
        }
    }

    /// Returns `true` if this is a `Value(T)` (not null, not omitted).
    pub const fn is_valid(&self) -> bool {
        matches!(self, Self::Value(_))
    }

    /// Returns the inner value if `Value(T)`, otherwise returns the fallback.
    pub fn unwrap_or(self, fallback: T) -> T {
        match self {
            Self::Value(v) => v,
            _ => fallback,
        }
    }

    /// Returns the inner value if `Value(T)`, otherwise returns the result of `f`.
    pub fn unwrap_or_else(self, f: impl FnOnce() -> T) -> T {
        match self {
            Self::Value(v) => v,
            _ => f(),
        }
    }
}

impl<T> From<T> for Opt<T> {
    fn from(value: T) -> Self {
        Self::Value(value)
    }
}

impl<T> From<Option<T>> for Opt<T> {
    fn from(value: Option<T>) -> Self {
        match value {
            Some(v) => Self::Value(v),
            None => Self::Null,
        }
    }
}

impl<T: std::fmt::Display> std::fmt::Display for Opt<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Opt::Value(v) => write!(f, "{}", v),
            Opt::Null => write!(f, "null"),
            Opt::Omitted => write!(f, "<omitted>"),
        }
    }
}

impl<T: Serialize> Serialize for Opt<T> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::Omitted | Self::Null => serializer.serialize_none(),
            Self::Value(value) => value.serialize(serializer),
        }
    }
}

impl<'de, T> Deserialize<'de> for Opt<T>
where
    T: Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Option::<T>::deserialize(deserializer).map(|value| match value {
            Some(v) => Self::Value(v),
            None => Self::Null,
        })
    }
}

#[cfg(test)]
mod tests {
    use serde::{Deserialize, Serialize};

    use super::Opt;

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    struct Payload {
        #[serde(default, skip_serializing_if = "Opt::is_omitted")]
        value: Opt<String>,
    }

    #[test]
    fn omitted_field_is_skipped() {
        let payload = Payload {
            value: Opt::Omitted,
        };
        let json = serde_json::to_string(&payload).expect("serialize");
        assert_eq!(json, "{}");
    }

    #[test]
    fn null_and_value_serialize() {
        let null_payload = Payload { value: Opt::Null };
        let null_json = serde_json::to_string(&null_payload).expect("serialize");
        assert_eq!(null_json, r#"{"value":null}"#);

        let value_payload = Payload {
            value: Opt::Value("x".to_string()),
        };
        let value_json = serde_json::to_string(&value_payload).expect("serialize");
        assert_eq!(value_json, r#"{"value":"x"}"#);
    }

    #[test]
    fn missing_field_defaults_to_omitted() {
        let payload: Payload = serde_json::from_str("{}").expect("deserialize");
        assert_eq!(payload.value, Opt::Omitted);
    }

    #[test]
    fn null_and_value_deserialize() {
        let null_payload: Payload =
            serde_json::from_str(r#"{"value":null}"#).expect("deserialize null");
        assert_eq!(null_payload.value, Opt::Null);

        let value_payload: Payload =
            serde_json::from_str(r#"{"value":"abc"}"#).expect("deserialize value");
        assert_eq!(value_payload.value, Opt::Value("abc".to_string()));
    }

    #[test]
    fn helper_methods_work() {
        let value = Opt::Value(2_i32);
        assert!(!value.is_omitted());
        assert!(!value.is_null());
        assert_eq!(value.as_ref(), Opt::Value(&2_i32));
        assert_eq!(value.map(|v| v + 1), Opt::Value(3));
    }
}
