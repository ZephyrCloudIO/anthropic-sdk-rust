use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Usage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_tokens: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_tokens: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_creation_input_tokens: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_read_input_tokens: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_creation: Option<CacheCreation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inference_geo: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server_tool_use: Option<ServerToolUsage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service_tier: Option<UsageServiceTier>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iterations: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct CacheCreation {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ephemeral_5m_input_tokens: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ephemeral_1h_input_tokens: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ServerToolUsage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_fetch_requests: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_search_requests: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum UsageServiceTier {
    #[default]
    Standard,
    Priority,
    Batch,
    Other(String),
}

impl UsageServiceTier {
    fn from_known_str(value: &str) -> Option<Self> {
        match value {
            "standard" => Some(Self::Standard),
            "priority" => Some(Self::Priority),
            "batch" => Some(Self::Batch),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Self::Standard => "standard",
            Self::Priority => "priority",
            Self::Batch => "batch",
            Self::Other(value) => value.as_str(),
        }
    }
}

impl From<String> for UsageServiceTier {
    fn from(value: String) -> Self {
        match Self::from_known_str(value.as_str()) {
            Some(tier) => tier,
            None => Self::Other(value),
        }
    }
}

impl From<&str> for UsageServiceTier {
    fn from(value: &str) -> Self {
        match Self::from_known_str(value) {
            Some(tier) => tier,
            None => Self::Other(value.to_owned()),
        }
    }
}

impl Serialize for UsageServiceTier {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for UsageServiceTier {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Ok(Self::from(raw))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum StopReason {
    #[default]
    EndTurn,
    MaxTokens,
    StopSequence,
    ToolUse,
    PauseTurn,
    ContentFilter,
    Refusal,
    Compaction,
    ModelContextWindowExceeded,
    Other(String),
}

impl StopReason {
    fn from_known_str(value: &str) -> Option<Self> {
        match value {
            "end_turn" => Some(Self::EndTurn),
            "max_tokens" => Some(Self::MaxTokens),
            "stop_sequence" => Some(Self::StopSequence),
            "tool_use" => Some(Self::ToolUse),
            "pause_turn" => Some(Self::PauseTurn),
            "content_filter" => Some(Self::ContentFilter),
            "refusal" => Some(Self::Refusal),
            "compaction" => Some(Self::Compaction),
            "model_context_window_exceeded" => Some(Self::ModelContextWindowExceeded),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Self::EndTurn => "end_turn",
            Self::MaxTokens => "max_tokens",
            Self::StopSequence => "stop_sequence",
            Self::ToolUse => "tool_use",
            Self::PauseTurn => "pause_turn",
            Self::ContentFilter => "content_filter",
            Self::Refusal => "refusal",
            Self::Compaction => "compaction",
            Self::ModelContextWindowExceeded => "model_context_window_exceeded",
            Self::Other(value) => value.as_str(),
        }
    }
}

impl From<String> for StopReason {
    fn from(value: String) -> Self {
        match Self::from_known_str(value.as_str()) {
            Some(reason) => reason,
            None => Self::Other(value),
        }
    }
}

impl From<&str> for StopReason {
    fn from(value: &str) -> Self {
        match Self::from_known_str(value) {
            Some(reason) => reason,
            None => Self::Other(value.to_owned()),
        }
    }
}

impl Serialize for StopReason {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for StopReason {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Ok(Self::from(raw))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct RefusalStopDetails {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<RefusalStopDetailsCategory>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum RefusalStopDetailsCategory {
    Cyber,
    Bio,
    #[default]
    Unknown,
    Other(String),
}

impl RefusalStopDetailsCategory {
    fn from_known_str(value: &str) -> Option<Self> {
        match value {
            "cyber" => Some(Self::Cyber),
            "bio" => Some(Self::Bio),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Self::Cyber => "cyber",
            Self::Bio => "bio",
            Self::Unknown => "unknown",
            Self::Other(value) => value.as_str(),
        }
    }
}

impl From<String> for RefusalStopDetailsCategory {
    fn from(value: String) -> Self {
        match Self::from_known_str(value.as_str()) {
            Some(category) => category,
            None => Self::Other(value),
        }
    }
}

impl From<&str> for RefusalStopDetailsCategory {
    fn from(value: &str) -> Self {
        match Self::from_known_str(value) {
            Some(category) => category,
            None => Self::Other(value.to_owned()),
        }
    }
}

impl Serialize for RefusalStopDetailsCategory {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RefusalStopDetailsCategory {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Ok(Self::from(raw))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Metadata {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct RateLimit {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requests_remaining: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requests_reset_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tokens_remaining: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tokens_reset_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ErrorBody {
    pub error: ApiError,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "type")]
    pub r#type: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApiError {
    #[serde(rename = "type")]
    pub kind: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub param: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}

impl Default for ApiError {
    fn default() -> Self {
        Self {
            kind: "invalid_request_error".to_owned(),
            message: String::new(),
            param: None,
            code: None,
        }
    }
}

/// Typed API error variants matching Go's ErrorObjectUnion.
#[non_exhaustive]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ApiErrorKind {
    InvalidRequestError {
        message: String,
    },
    AuthenticationError {
        message: String,
    },
    BillingError {
        message: String,
    },
    PermissionError {
        message: String,
    },
    NotFoundError {
        message: String,
    },
    RateLimitError {
        message: String,
    },
    #[serde(rename = "timeout_error")]
    GatewayTimeoutError {
        message: String,
    },
    OverloadedError {
        message: String,
    },
    #[serde(rename = "api_error")]
    ApiError {
        message: String,
    },
    #[serde(other)]
    Unknown,
}
