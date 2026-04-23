use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};

use crate::types::message::{
    ContentBlock, ContentBlockDelta, Message, MessageCountTokensRequest, MessageRequest,
    TokenTaskBudget,
};
use crate::types::shared::{ApiError, Usage};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum BetaFeature {
    MessageBatches20240924,
    PromptCaching,
    PromptCaching20240731,
    ComputerUse,
    ComputerUse20241022,
    ComputerUse20250124,
    Pdfs20240925,
    TokenCounting20241101,
    TokenEfficientTools20250219,
    Output128k20250219,
    Files,
    FilesApi20250414,
    McpClient20250404,
    McpClient20251120,
    DevFullThinking20250514,
    InterleavedThinking20250514,
    CodeExecution20250522,
    ExtendedCacheTtl20250411,
    Context1m20250807,
    ContextManagement20250627,
    ModelContextWindowExceeded20250826,
    Skills,
    Skills20251002,
    FastMode20260201,
    Output300k20260324,
    UserProfiles20260324,
    AdvisorTool20260301,
    Other(String),
}

impl BetaFeature {
    pub fn as_str(&self) -> &str {
        match self {
            Self::MessageBatches20240924 => "message-batches-2024-09-24",
            Self::PromptCaching | Self::PromptCaching20240731 => "prompt-caching-2024-07-31",
            Self::ComputerUse | Self::ComputerUse20250124 => "computer-use-2025-01-24",
            Self::ComputerUse20241022 => "computer-use-2024-10-22",
            Self::Pdfs20240925 => "pdfs-2024-09-25",
            Self::TokenCounting20241101 => "token-counting-2024-11-01",
            Self::TokenEfficientTools20250219 => "token-efficient-tools-2025-02-19",
            Self::Output128k20250219 => "output-128k-2025-02-19",
            Self::Files | Self::FilesApi20250414 => "files-api-2025-04-14",
            Self::McpClient20250404 => "mcp-client-2025-04-04",
            Self::McpClient20251120 => "mcp-client-2025-11-20",
            Self::DevFullThinking20250514 => "dev-full-thinking-2025-05-14",
            Self::InterleavedThinking20250514 => "interleaved-thinking-2025-05-14",
            Self::CodeExecution20250522 => "code-execution-2025-05-22",
            Self::ExtendedCacheTtl20250411 => "extended-cache-ttl-2025-04-11",
            Self::Context1m20250807 => "context-1m-2025-08-07",
            Self::ContextManagement20250627 => "context-management-2025-06-27",
            Self::ModelContextWindowExceeded20250826 => "model-context-window-exceeded-2025-08-26",
            Self::Skills | Self::Skills20251002 => "skills-2025-10-02",
            Self::FastMode20260201 => "fast-mode-2026-02-01",
            Self::Output300k20260324 => "output-300k-2026-03-24",
            Self::UserProfiles20260324 => "user-profiles-2026-03-24",
            Self::AdvisorTool20260301 => "advisor-tool-2026-03-01",
            Self::Other(value) => value.as_str(),
        }
    }
}

impl AsRef<str> for BetaFeature {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl Serialize for BetaFeature {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for BetaFeature {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "message-batches-2024-09-24" => Self::MessageBatches20240924,
            "prompt-caching-2024-07-31" => Self::PromptCaching20240731,
            "computer-use-2024-10-22" => Self::ComputerUse20241022,
            "computer-use-2025-01-24" => Self::ComputerUse20250124,
            "pdfs-2024-09-25" => Self::Pdfs20240925,
            "token-counting-2024-11-01" => Self::TokenCounting20241101,
            "token-efficient-tools-2025-02-19" => Self::TokenEfficientTools20250219,
            "output-128k-2025-02-19" => Self::Output128k20250219,
            "files-api-2025-04-14" => Self::FilesApi20250414,
            "mcp-client-2025-04-04" => Self::McpClient20250404,
            "mcp-client-2025-11-20" => Self::McpClient20251120,
            "dev-full-thinking-2025-05-14" => Self::DevFullThinking20250514,
            "interleaved-thinking-2025-05-14" => Self::InterleavedThinking20250514,
            "code-execution-2025-05-22" => Self::CodeExecution20250522,
            "extended-cache-ttl-2025-04-11" => Self::ExtendedCacheTtl20250411,
            "context-1m-2025-08-07" => Self::Context1m20250807,
            "context-management-2025-06-27" => Self::ContextManagement20250627,
            "model-context-window-exceeded-2025-08-26" => Self::ModelContextWindowExceeded20250826,
            "skills-2025-10-02" => Self::Skills20251002,
            "fast-mode-2026-02-01" => Self::FastMode20260201,
            "output-300k-2026-03-24" => Self::Output300k20260324,
            "user-profiles-2026-03-24" => Self::UserProfiles20260324,
            "advisor-tool-2026-03-01" => Self::AdvisorTool20260301,
            _ => Self::Other(value),
        })
    }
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
    #[serde(rename = "type", default = "BetaJsonOutputFormat::default_type")]
    pub kind: String,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

impl BetaJsonOutputFormat {
    pub fn new(schema: Value) -> Self {
        Self {
            schema,
            kind: Self::default_type(),
            extra: Map::new(),
        }
    }

    fn default_type() -> String {
        "json_schema".to_owned()
    }

    #[cfg(feature = "schemars")]
    pub fn from_json_schema<T>() -> Self
    where
        T: schemars::JsonSchema,
    {
        let schema = schemars::schema_for!(T);
        let schema = serde_json::to_value(schema).unwrap_or(Value::Null);
        Self::new(crate::util::schema::normalize_schema(&schema))
    }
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

impl BetaMessageResponse {
    pub fn parse_output<T>(&self) -> Result<T, crate::types::message::StructuredOutputError>
    where
        T: DeserializeOwned,
    {
        self.message.parse_output()
    }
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_details: Option<crate::types::shared::RefusalStopDetails>,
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

// ---------------------------------------------------------------------------
// MCP Tool Types
// ---------------------------------------------------------------------------

/// MCP tool use content block.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaMCPToolUseBlock {
    pub id: String,
    /// The name of the MCP tool.
    pub name: String,
    pub input: serde_json::Value,
    /// The name of the MCP server.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server_name: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

/// MCP tool use block param (request-side).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaMCPToolUseBlockParam {
    pub id: String,
    pub input: serde_json::Value,
    pub name: String,
    /// The name of the MCP server.
    pub server_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<crate::types::message::CacheControl>,
    #[serde(rename = "type", default = "default_mcp_tool_use_type")]
    pub block_type: String,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_mcp_tool_use_type() -> String {
    "mcp_tool_use".to_string()
}

/// MCP tool result content — either text or unknown.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BetaMCPToolResultContent {
    Text {
        text: String,
    },
    #[serde(other)]
    Unknown,
}

/// MCP tool result content block.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaMCPToolResultBlock {
    pub tool_use_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_error: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<serde_json::Value>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

/// MCP tool result block param (request-side).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaRequestMCPToolResultBlockParam {
    pub tool_use_id: String,
    #[serde(rename = "type", default = "default_mcp_tool_result_type")]
    pub block_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_error: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<crate::types::message::CacheControl>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_mcp_tool_result_type() -> String {
    "mcp_tool_result".to_string()
}

/// Per-tool configuration within an MCP toolset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaMCPToolConfigParam {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defer_loading: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

/// Default configuration for tools in an MCP toolset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaMCPToolDefaultConfigParam {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defer_loading: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

/// Configuration for a group of tools from an MCP server.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaMCPToolsetParam {
    /// Name of the MCP server to configure tools for.
    pub mcp_server_name: String,
    #[serde(rename = "type", default = "default_mcp_toolset_type")]
    pub toolset_type: String,
    /// Configuration overrides for specific tools, keyed by tool name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub configs: Option<std::collections::HashMap<String, BetaMCPToolConfigParam>>,
    /// Default configuration applied to all tools from this server.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_config: Option<BetaMCPToolDefaultConfigParam>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<crate::types::message::CacheControl>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_mcp_toolset_type() -> String {
    "mcp_toolset".to_string()
}

/// MCP server tool configuration for request-side server definitions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaRequestMCPServerToolConfigurationParam {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_tools: Vec<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

/// MCP server URL definition param.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaRequestMCPServerURLDefinitionParam {
    pub name: String,
    pub url: String,
    #[serde(rename = "type", default = "default_mcp_server_url_type")]
    pub server_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authorization_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_configuration: Option<BetaRequestMCPServerToolConfigurationParam>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_mcp_server_url_type() -> String {
    "url".to_string()
}

// ---------------------------------------------------------------------------
// Memory Tool Types
// ---------------------------------------------------------------------------

/// Memory tool parameter for beta memory management (version 20250818).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaMemoryTool20250818Param {
    #[serde(rename = "type", default = "default_memory_tool_type")]
    pub tool_type: String,
    #[serde(rename = "name", default = "default_memory_tool_name")]
    pub tool_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defer_loading: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_callers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<crate::types::message::CacheControl>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub input_examples: Vec<serde_json::Value>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_memory_tool_type() -> String {
    "memory_20250818".to_string()
}

fn default_memory_tool_name() -> String {
    "memory".to_string()
}

/// Memory tool command (view).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaMemoryTool20250818ViewCommand {
    pub command: String,
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view_range: Option<Vec<i64>>,
}

/// Memory tool command (create).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaMemoryTool20250818CreateCommand {
    pub command: String,
    pub file_text: String,
    pub path: String,
}

/// Memory tool command (str_replace).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaMemoryTool20250818StrReplaceCommand {
    pub command: String,
    pub new_str: String,
    pub old_str: String,
    pub path: String,
}

/// Memory tool command (insert).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaMemoryTool20250818InsertCommand {
    pub command: String,
    pub insert_line: i64,
    pub insert_text: String,
    pub path: String,
}

/// Memory tool command (delete).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaMemoryTool20250818DeleteCommand {
    pub command: String,
    pub path: String,
}

/// Memory tool command (rename).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaMemoryTool20250818RenameCommand {
    pub command: String,
    pub new_path: String,
    pub old_path: String,
}

/// Union of all memory tool commands.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case")]
pub enum BetaMemoryToolCommand {
    View {
        path: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        view_range: Option<Vec<i64>>,
    },
    Create {
        path: String,
        file_text: String,
    },
    StrReplace {
        path: String,
        old_str: String,
        new_str: String,
    },
    Insert {
        path: String,
        insert_line: i64,
        insert_text: String,
    },
    Delete {
        path: String,
    },
    Rename {
        old_path: String,
        new_path: String,
    },
    #[serde(other)]
    Unknown,
}

// ---------------------------------------------------------------------------
// Compaction Types
// ---------------------------------------------------------------------------

/// A compaction block returned when autocompact is triggered.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaCompactionBlock {
    /// Summary of compacted content, or null if compaction failed.
    pub content: String,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

/// A compaction block param (request-side) containing summary of previous context.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaCompactionBlockParam {
    #[serde(rename = "type", default = "default_compaction_type")]
    pub block_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<crate::types::message::CacheControl>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_compaction_type() -> String {
    "compaction".to_string()
}

/// Streaming delta for compaction content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaCompactionContentBlockDelta {
    pub content: String,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

/// Token usage for a compaction iteration.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaCompactionIterationUsage {
    #[serde(default)]
    pub cache_creation_input_tokens: u32,
    #[serde(default)]
    pub cache_read_input_tokens: u32,
    #[serde(default)]
    pub input_tokens: u32,
    #[serde(default)]
    pub output_tokens: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_creation: Option<Value>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

// ---------------------------------------------------------------------------
// WebFetch Block Types
// ---------------------------------------------------------------------------

/// Web fetch result block — contains fetched web content.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaWebFetchBlock {
    /// The fetched content as a document block.
    pub content: Value,
    /// ISO 8601 timestamp when the content was retrieved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retrieved_at: Option<String>,
    /// Fetched content URL.
    pub url: String,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

/// Web fetch result block param (request-side).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaWebFetchBlockParam {
    pub content: Value,
    pub url: String,
    #[serde(rename = "type", default = "default_web_fetch_result_type")]
    pub block_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retrieved_at: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_web_fetch_result_type() -> String {
    "web_fetch_result".to_string()
}

// ---------------------------------------------------------------------------
// Versioned Tool Param Types
// ---------------------------------------------------------------------------

/// Bash tool parameter (version 20241022).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaToolBash20241022Param {
    #[serde(rename = "type", default = "default_bash_20241022_type")]
    pub tool_type: String,
    #[serde(rename = "name", default = "default_bash_name")]
    pub tool_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defer_loading: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_callers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<crate::types::message::CacheControl>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub input_examples: Vec<serde_json::Value>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_bash_20241022_type() -> String {
    "bash_20241022".to_string()
}

fn default_bash_name() -> String {
    "bash".to_string()
}

/// Bash tool parameter (version 20250124).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaToolBash20250124Param {
    #[serde(rename = "type", default = "default_bash_20250124_type")]
    pub tool_type: String,
    #[serde(rename = "name", default = "default_bash_name")]
    pub tool_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defer_loading: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_callers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<crate::types::message::CacheControl>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub input_examples: Vec<serde_json::Value>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_bash_20250124_type() -> String {
    "bash_20250124".to_string()
}

/// Computer use tool parameter (version 20241022).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaToolComputerUse20241022Param {
    #[serde(rename = "type", default = "default_computer_20241022_type")]
    pub tool_type: String,
    #[serde(rename = "name", default = "default_computer_name")]
    pub tool_name: String,
    /// The width of the display in pixels.
    pub display_width_px: u32,
    /// The height of the display in pixels.
    pub display_height_px: u32,
    /// The X11 display number (e.g. 0, 1) for the display.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_number: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defer_loading: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_callers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<crate::types::message::CacheControl>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub input_examples: Vec<serde_json::Value>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_computer_20241022_type() -> String {
    "computer_20241022".to_string()
}

fn default_computer_name() -> String {
    "computer".to_string()
}

/// Computer use tool parameter (version 20250124).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaToolComputerUse20250124Param {
    #[serde(rename = "type", default = "default_computer_20250124_type")]
    pub tool_type: String,
    #[serde(rename = "name", default = "default_computer_name")]
    pub tool_name: String,
    /// The width of the display in pixels.
    pub display_width_px: u32,
    /// The height of the display in pixels.
    pub display_height_px: u32,
    /// The X11 display number (e.g. 0, 1) for the display.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_number: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defer_loading: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_callers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<crate::types::message::CacheControl>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub input_examples: Vec<serde_json::Value>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_computer_20250124_type() -> String {
    "computer_20250124".to_string()
}

/// Computer use tool parameter (version 20251124).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaToolComputerUse20251124Param {
    #[serde(rename = "type", default = "default_computer_20251124_type")]
    pub tool_type: String,
    #[serde(rename = "name", default = "default_computer_name")]
    pub tool_name: String,
    /// The width of the display in pixels.
    pub display_width_px: u32,
    /// The height of the display in pixels.
    pub display_height_px: u32,
    /// The X11 display number (e.g. 0, 1) for the display.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_number: Option<u32>,
    /// Whether to enable an action to take a zoomed-in screenshot of the screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enable_zoom: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defer_loading: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_callers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<crate::types::message::CacheControl>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub input_examples: Vec<serde_json::Value>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_computer_20251124_type() -> String {
    "computer_20251124".to_string()
}

/// Text editor tool parameter (version 20241022).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaToolTextEditor20241022Param {
    #[serde(rename = "type", default = "default_text_editor_20241022_type")]
    pub tool_type: String,
    #[serde(rename = "name", default = "default_str_replace_editor_name")]
    pub tool_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defer_loading: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_callers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<crate::types::message::CacheControl>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub input_examples: Vec<serde_json::Value>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_text_editor_20241022_type() -> String {
    "text_editor_20241022".to_string()
}

fn default_str_replace_editor_name() -> String {
    "str_replace_editor".to_string()
}

/// Text editor tool parameter (version 20250124).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaToolTextEditor20250124Param {
    #[serde(rename = "type", default = "default_text_editor_20250124_type")]
    pub tool_type: String,
    #[serde(rename = "name", default = "default_str_replace_editor_name")]
    pub tool_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defer_loading: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_callers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<crate::types::message::CacheControl>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub input_examples: Vec<serde_json::Value>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_text_editor_20250124_type() -> String {
    "text_editor_20250124".to_string()
}

/// Text editor tool parameter (version 20250429).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaToolTextEditor20250429Param {
    #[serde(rename = "type", default = "default_text_editor_20250429_type")]
    pub tool_type: String,
    #[serde(rename = "name", default = "default_str_replace_based_edit_tool_name")]
    pub tool_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defer_loading: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_callers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<crate::types::message::CacheControl>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub input_examples: Vec<serde_json::Value>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_text_editor_20250429_type() -> String {
    "text_editor_20250429".to_string()
}

fn default_str_replace_based_edit_tool_name() -> String {
    "str_replace_based_edit_tool".to_string()
}

/// Text editor tool parameter (version 20250728).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaToolTextEditor20250728Param {
    #[serde(rename = "type", default = "default_text_editor_20250728_type")]
    pub tool_type: String,
    #[serde(rename = "name", default = "default_str_replace_based_edit_tool_name")]
    pub tool_name: String,
    /// Maximum number of characters to display when viewing a file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_characters: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defer_loading: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_callers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<crate::types::message::CacheControl>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub input_examples: Vec<serde_json::Value>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_text_editor_20250728_type() -> String {
    "text_editor_20250728".to_string()
}

// ---------------------------------------------------------------------------
// Other Missing Types
// ---------------------------------------------------------------------------

/// User location parameter for web search.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaUserLocationParam {
    #[serde(rename = "type", default = "default_user_location_type")]
    pub location_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_user_location_type() -> String {
    "approximate".to_string()
}

/// Container parameters with skills to be loaded (request-side).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaContainerParams {
    /// Container id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// List of skills to load in the container.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skills: Vec<Value>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

/// Skill parameters used within container configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaSkillParams {
    pub id: String,
    #[serde(rename = "type", default = "default_skill_params_type")]
    pub skill_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_skill_params_type() -> String {
    "skill".to_string()
}

/// Direct caller — indicates that the tool was called directly.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaDirectCaller {
    #[serde(rename = "type")]
    pub caller_type: String,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

/// Direct caller param (request-side).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaDirectCallerParam {
    #[serde(rename = "type", default = "default_direct_caller_type")]
    pub caller_type: String,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_direct_caller_type() -> String {
    "direct".to_string()
}

/// Server tool caller information.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaServerToolCaller {
    #[serde(rename = "type")]
    pub caller_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_name: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

/// Server tool caller param (request-side).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaServerToolCallerParam {
    #[serde(rename = "type", default = "default_server_tool_caller_type")]
    pub caller_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_name: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_server_tool_caller_type() -> String {
    "server_tool".to_string()
}

/// Server tool caller 20260120 with code execution tool name.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaServerToolCaller20260120 {
    #[serde(rename = "type")]
    pub caller_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code_execution_tool_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_name: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

/// Server tool caller 20260120 param (request-side).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaServerToolCaller20260120Param {
    #[serde(rename = "type", default = "default_server_tool_caller_20260120_type")]
    pub caller_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code_execution_tool_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_name: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_server_tool_caller_20260120_type() -> String {
    "code_execution_20260120".to_string()
}

// ---------------------------------------------------------------------------
// Code Execution Tool Params (versioned)
// ---------------------------------------------------------------------------

/// Code execution tool parameter (version 20250522).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaCodeExecutionTool20250522Param {
    #[serde(rename = "type", default = "default_code_execution_20250522_type")]
    pub tool_type: String,
    #[serde(rename = "name", default = "default_code_execution_name")]
    pub tool_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defer_loading: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_callers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<crate::types::message::CacheControl>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_code_execution_20250522_type() -> String {
    "code_execution_20250522".to_string()
}

fn default_code_execution_name() -> String {
    "code_execution".to_string()
}

/// Code execution tool parameter (version 20250825).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaCodeExecutionTool20250825Param {
    #[serde(rename = "type", default = "default_code_execution_20250825_type")]
    pub tool_type: String,
    #[serde(rename = "name", default = "default_code_execution_name")]
    pub tool_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defer_loading: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_callers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<crate::types::message::CacheControl>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_code_execution_20250825_type() -> String {
    "code_execution_20250825".to_string()
}

/// Code execution tool parameter (version 20260120) with REPL state persistence
/// (daemon mode + gVisor checkpoint).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaCodeExecutionTool20260120Param {
    #[serde(rename = "type", default = "default_code_execution_20260120_type")]
    pub tool_type: String,
    #[serde(rename = "name", default = "default_code_execution_name")]
    pub tool_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defer_loading: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_callers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<crate::types::message::CacheControl>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_code_execution_20260120_type() -> String {
    "code_execution_20260120".to_string()
}

// ---------------------------------------------------------------------------
// Web Search Tool Params (versioned)
// ---------------------------------------------------------------------------

/// Web search tool parameter (version 20250305).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaWebSearchTool20250305Param {
    #[serde(rename = "type", default = "default_web_search_20250305_type")]
    pub tool_type: String,
    #[serde(rename = "name", default = "default_web_search_name")]
    pub tool_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_uses: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defer_loading: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_domains: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocked_domains: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_callers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<crate::types::message::CacheControl>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_location: Option<BetaUserLocationParam>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_web_search_20250305_type() -> String {
    "web_search_20250305".to_string()
}

fn default_web_search_name() -> String {
    "web_search".to_string()
}

/// Web search tool parameter (version 20260209).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaWebSearchTool20260209Param {
    #[serde(rename = "type", default = "default_web_search_20260209_type")]
    pub tool_type: String,
    #[serde(rename = "name", default = "default_web_search_name")]
    pub tool_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_uses: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defer_loading: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_domains: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocked_domains: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_callers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<crate::types::message::CacheControl>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_location: Option<BetaUserLocationParam>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_web_search_20260209_type() -> String {
    "web_search_20260209".to_string()
}

// ---------------------------------------------------------------------------
// Web Fetch Tool Params (versioned)
// ---------------------------------------------------------------------------

/// Citations configuration for web fetch tools.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaCitationsConfigParam {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

/// Web fetch tool parameter (version 20250910).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaWebFetchTool20250910Param {
    #[serde(rename = "type", default = "default_web_fetch_20250910_type")]
    pub tool_type: String,
    #[serde(rename = "name", default = "default_web_fetch_name")]
    pub tool_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_content_tokens: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_uses: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defer_loading: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_domains: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocked_domains: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_callers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<crate::types::message::CacheControl>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub citations: Option<BetaCitationsConfigParam>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_web_fetch_20250910_type() -> String {
    "web_fetch_20250910".to_string()
}

fn default_web_fetch_name() -> String {
    "web_fetch".to_string()
}

/// Web fetch tool parameter (version 20260209).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaWebFetchTool20260209Param {
    #[serde(rename = "type", default = "default_web_fetch_20260209_type")]
    pub tool_type: String,
    #[serde(rename = "name", default = "default_web_fetch_name")]
    pub tool_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_content_tokens: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_uses: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defer_loading: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_domains: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocked_domains: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_callers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<crate::types::message::CacheControl>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub citations: Option<BetaCitationsConfigParam>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_web_fetch_20260209_type() -> String {
    "web_fetch_20260209".to_string()
}

/// Web fetch tool parameter (version 20260309) with cache control.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaWebFetchTool20260309Param {
    #[serde(rename = "type", default = "default_web_fetch_20260309_type")]
    pub tool_type: String,
    #[serde(rename = "name", default = "default_web_fetch_name")]
    pub tool_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_content_tokens: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_uses: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defer_loading: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
    /// Whether to use cached content. Set to false to bypass the cache and fetch
    /// fresh content.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub use_cache: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_domains: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocked_domains: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_callers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<crate::types::message::CacheControl>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub citations: Option<BetaCitationsConfigParam>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_web_fetch_20260309_type() -> String {
    "web_fetch_20260309".to_string()
}

// ---------------------------------------------------------------------------
// Tool Search Tool Params (versioned)
// ---------------------------------------------------------------------------

/// Tool search tool parameter using BM25 algorithm (version 20251119).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaToolSearchToolBm2520251119Param {
    #[serde(rename = "type", default = "default_tool_search_bm25_20251119_type")]
    pub tool_type: String,
    #[serde(rename = "name", default = "default_tool_search_bm25_name")]
    pub tool_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defer_loading: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_callers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<crate::types::message::CacheControl>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub input_examples: Vec<serde_json::Value>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_tool_search_bm25_20251119_type() -> String {
    "tool_search_tool_bm25_20251119".to_string()
}

fn default_tool_search_bm25_name() -> String {
    "tool_search_tool_bm25".to_string()
}

/// Tool search tool parameter using regex (version 20251119).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaToolSearchToolRegex20251119Param {
    #[serde(rename = "type", default = "default_tool_search_regex_20251119_type")]
    pub tool_type: String,
    #[serde(rename = "name", default = "default_tool_search_regex_name")]
    pub tool_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defer_loading: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_callers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<crate::types::message::CacheControl>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_tool_search_regex_20251119_type() -> String {
    "tool_search_tool_regex_20251119".to_string()
}

fn default_tool_search_regex_name() -> String {
    "tool_search_tool_regex".to_string()
}

// ---------------------------------------------------------------------------
// Code Execution Result Block Types
// ---------------------------------------------------------------------------

/// Output block within a code execution result (file reference).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaCodeExecutionOutputBlock {
    pub file_id: String,
    #[serde(rename = "type", default = "default_code_execution_output_type")]
    pub block_type: String,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_code_execution_output_type() -> String {
    "code_execution_output".to_string()
}

/// Encrypted code execution result block -- contains encrypted stdout for
/// PFC + web_search results.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaEncryptedCodeExecutionResultBlock {
    pub content: Vec<BetaCodeExecutionOutputBlock>,
    pub encrypted_stdout: String,
    pub return_code: i64,
    pub stderr: String,
    #[serde(
        rename = "type",
        default = "default_encrypted_code_execution_result_type"
    )]
    pub block_type: String,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_encrypted_code_execution_result_type() -> String {
    "encrypted_code_execution_result".to_string()
}

// ---------------------------------------------------------------------------
// Output Config
// ---------------------------------------------------------------------------

/// Effort level for output configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum BetaOutputConfigEffort {
    Low,
    Medium,
    High,
    Xhigh,
    Max,
}

/// Output configuration parameter with effort level and optional format.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaOutputConfigParam {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<BetaOutputConfigEffort>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<BetaJsonOutputFormat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task_budget: Option<TokenTaskBudget>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

// ---------------------------------------------------------------------------
// Content Block Source
// ---------------------------------------------------------------------------

/// Content block source parameter -- a reference to content by type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaContentBlockSourceParam {
    /// The content, which can be a string or an array of content blocks.
    pub content: serde_json::Value,
    #[serde(rename = "type", default = "default_content_block_source_type")]
    pub source_type: String,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

fn default_content_block_source_type() -> String {
    "content".to_string()
}
