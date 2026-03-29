use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};

use crate::types::message::{
    ContentBlock, ContentBlockDelta, Message, MessageCountTokensRequest, MessageRequest,
};
use crate::types::shared::{ApiError, Usage};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum BetaFeature {
    PromptCaching,
    ComputerUse,
    Files,
    Skills,
    Other(String),
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum BetaTypedOrRaw<T> {
    Typed(T),
    Raw(Value),
}

impl<T> Serialize for BetaTypedOrRaw<T>
where
    T: Serialize,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::Typed(value) => value.serialize(serializer),
            Self::Raw(raw) => raw.serialize(serializer),
        }
    }
}

impl<'de, T> Deserialize<'de> for BetaTypedOrRaw<T>
where
    T: DeserializeOwned,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = Value::deserialize(deserializer)?;
        match serde_json::from_value::<T>(value.clone()) {
            Ok(parsed) => Ok(Self::Typed(parsed)),
            Err(_) => Ok(Self::Raw(value)),
        }
    }
}

impl<T> From<T> for BetaTypedOrRaw<T> {
    fn from(value: T) -> Self {
        Self::Typed(value)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaContextManagementConfig {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edits: Vec<BetaTypedOrRaw<BetaContextManagementEdit>>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum BetaContextManagementEdit {
    ClearToolUses20250919 {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        clear_at_least: Option<Value>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        clear_tool_inputs: Option<Value>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        exclude_tools: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        keep: Option<Value>,
        #[serde(default, flatten)]
        extra: Map<String, Value>,
    },
    ClearThinking20251015 {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        keep: Option<Value>,
        #[serde(default, flatten)]
        extra: Map<String, Value>,
    },
    Compact20260112 {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        instructions: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pause_after_compaction: Option<bool>,
        #[serde(default, flatten)]
        extra: Map<String, Value>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaRequestMcpServerToolConfiguration {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_tools: Vec<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaRequestMcpServer {
    pub name: String,
    pub url: String,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authorization_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_configuration: Option<BetaRequestMcpServerToolConfiguration>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaJsonOutputFormat {
    pub schema: Value,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaContainerInfo {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skills: Vec<Value>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaContextManagementResponse {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub applied_edits: Vec<BetaTypedOrRaw<BetaContextManagementAppliedEdit>>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum BetaContextManagementAppliedEdit {
    ClearToolUses20250919 {
        cleared_input_tokens: u64,
        cleared_tool_uses: u64,
    },
    ClearThinking20251015 {
        cleared_input_tokens: u64,
        cleared_thinking_turns: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaCountTokensContextManagementResponse {
    pub original_input_tokens: u32,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct BetaServerToolUsage {
    pub web_fetch_requests: u32,
    pub web_search_requests: u32,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum BetaIterationUsage {
    Message {
        cache_creation_input_tokens: u32,
        cache_read_input_tokens: u32,
        input_tokens: u32,
        output_tokens: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cache_creation: Option<Value>,
        #[serde(default, flatten)]
        extra: Map<String, Value>,
    },
    Compaction {
        cache_creation_input_tokens: u32,
        cache_read_input_tokens: u32,
        input_tokens: u32,
        output_tokens: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cache_creation: Option<Value>,
        #[serde(default, flatten)]
        extra: Map<String, Value>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaMessageRequest {
    #[serde(default, skip)]
    pub betas: Vec<BetaFeature>,
    #[serde(flatten)]
    pub params: MessageRequest,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<BetaRequestSpeed>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_management: Option<BetaTypedOrRaw<BetaContextManagementConfig>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mcp_servers: Vec<BetaTypedOrRaw<BetaRequestMcpServer>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_format: Option<BetaTypedOrRaw<BetaJsonOutputFormat>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaMessageResponse {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub applied_betas: Vec<BetaFeature>,
    #[serde(flatten)]
    pub message: Message,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container: Option<BetaTypedOrRaw<BetaContainerInfo>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_management: Option<BetaTypedOrRaw<BetaContextManagementResponse>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaMessageCountTokensRequest {
    #[serde(default, skip)]
    pub betas: Vec<BetaFeature>,
    #[serde(flatten)]
    pub params: MessageCountTokensRequest,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<BetaRequestSpeed>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_management: Option<BetaTypedOrRaw<BetaContextManagementConfig>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mcp_servers: Vec<BetaTypedOrRaw<BetaRequestMcpServer>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_format: Option<BetaTypedOrRaw<BetaJsonOutputFormat>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaMessageTokensCount {
    pub input_tokens: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_management: Option<BetaTypedOrRaw<BetaCountTokensContextManagementResponse>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum BetaRequestSpeed {
    Standard,
    Fast,
    Other(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum BetaStopReason {
    EndTurn,
    MaxTokens,
    StopSequence,
    ToolUse,
    PauseTurn,
    Compaction,
    Refusal,
    ModelContextWindowExceeded,
    ContentFilter,
    Other(String),
}

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::large_enum_variant)]
#[non_exhaustive]
pub enum BetaContentBlock {
    Typed(ContentBlock),
    Raw(Value),
}

impl Serialize for BetaContentBlock {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::Typed(content_block) => content_block.serialize(serializer),
            Self::Raw(raw) => raw.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for BetaContentBlock {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = Value::deserialize(deserializer)?;
        let is_typed_variant = matches!(
            value.get("type").and_then(Value::as_str),
            Some(
                "text"
                    | "image"
                    | "document"
                    | "tool_use"
                    | "server_tool_use"
                    | "search_result"
                    | "web_search_tool_result"
                    | "web_fetch_tool_result"
                    | "code_execution_tool_result"
                    | "bash_code_execution_tool_result"
                    | "text_editor_code_execution_tool_result"
                    | "tool_search_tool_result"
                    | "container_upload"
                    | "tool_result"
                    | "tool_reference"
                    | "thinking"
                    | "redacted_thinking"
            )
        );

        if is_typed_variant {
            let parsed =
                serde_json::from_value::<ContentBlock>(value.clone()).map_err(D::Error::custom)?;
            Ok(Self::Typed(parsed))
        } else {
            Ok(Self::Raw(value))
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum BetaContentBlockDelta {
    Typed(ContentBlockDelta),
    Raw(Value),
}

impl Serialize for BetaContentBlockDelta {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::Typed(delta) => delta.serialize(serializer),
            Self::Raw(raw) => raw.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for BetaContentBlockDelta {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = Value::deserialize(deserializer)?;
        let is_typed_variant = matches!(
            value.get("type").and_then(Value::as_str),
            Some(
                "text_delta"
                    | "input_json_delta"
                    | "citations_delta"
                    | "thinking_delta"
                    | "signature_delta"
            )
        );

        if is_typed_variant {
            let parsed = serde_json::from_value::<ContentBlockDelta>(value.clone())
                .map_err(D::Error::custom)?;
            Ok(Self::Typed(parsed))
        } else {
            Ok(Self::Raw(value))
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaMessageDelta {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container: Option<BetaTypedOrRaw<BetaContainerInfo>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_reason: Option<BetaStopReason>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_sequence: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaMessageDeltaUsage {
    #[serde(flatten)]
    pub usage: Usage,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iterations: Option<BetaTypedOrRaw<Vec<BetaTypedOrRaw<BetaIterationUsage>>>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server_tool_use: Option<BetaTypedOrRaw<BetaServerToolUsage>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum BetaMessageStreamEvent {
    MessageStart {
        message: BetaMessageResponse,
    },
    ContentBlockStart {
        index: usize,
        content_block: BetaContentBlock,
    },
    ContentBlockDelta {
        index: usize,
        delta: BetaContentBlockDelta,
    },
    ContentBlockStop {
        index: usize,
    },
    MessageDelta {
        delta: BetaMessageDelta,
        #[serde(default)]
        usage: BetaMessageDeltaUsage,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        context_management: Option<BetaTypedOrRaw<BetaContextManagementResponse>>,
    },
    MessageStop,
    Ping,
    Error {
        error: ApiError,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaMessageStreamEnvelope {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub beta: Option<BetaFeature>,
    #[serde(flatten)]
    pub event: BetaMessageStreamEvent,
}
