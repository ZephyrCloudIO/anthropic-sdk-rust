use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Indicates whether a capability is supported.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaCapabilitySupport {
    /// Whether this capability is supported by the model.
    #[serde(default)]
    pub supported: bool,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

/// Context management capability details.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaContextManagementCapability {
    /// Whether context management is supported by the model.
    #[serde(default)]
    pub supported: bool,
    /// Whether clear_thinking_20251015 is supported.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clear_thinking_20251015: Option<BetaCapabilitySupport>,
    /// Whether clear_tool_uses_20250919 is supported.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clear_tool_uses_20250919: Option<BetaCapabilitySupport>,
    /// Whether compact_20260112 is supported.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compact_20260112: Option<BetaCapabilitySupport>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

/// Effort (reasoning_effort) capability details.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaEffortCapability {
    /// Whether this capability is supported by the model.
    #[serde(default)]
    pub supported: bool,
    /// Whether the model supports high effort level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub high: Option<BetaCapabilitySupport>,
    /// Whether the model supports low effort level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub low: Option<BetaCapabilitySupport>,
    /// Whether the model supports max effort level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<BetaCapabilitySupport>,
    /// Whether the model supports medium effort level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub medium: Option<BetaCapabilitySupport>,
    /// Whether the model supports extra-high effort level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub xhigh: Option<BetaCapabilitySupport>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

/// Thinking capability details.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaThinkingCapability {
    /// Whether this capability is supported by the model.
    #[serde(default)]
    pub supported: bool,
    /// Supported thinking type configurations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub types: Option<BetaThinkingTypes>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

/// Supported thinking type configurations.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaThinkingTypes {
    /// Whether the model supports thinking with type 'adaptive' (auto).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adaptive: Option<BetaCapabilitySupport>,
    /// Whether the model supports thinking with type 'enabled'.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<BetaCapabilitySupport>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

/// Model capability information.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaModelCapabilities {
    /// Whether the model supports the Batch API.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub batch: Option<BetaCapabilitySupport>,
    /// Whether the model supports citation generation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub citations: Option<BetaCapabilitySupport>,
    /// Whether the model supports code execution tools.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code_execution: Option<BetaCapabilitySupport>,
    /// Context management support and available strategies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_management: Option<BetaContextManagementCapability>,
    /// Effort (reasoning_effort) support and available levels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<BetaEffortCapability>,
    /// Whether the model accepts image content blocks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_input: Option<BetaCapabilitySupport>,
    /// Whether the model accepts PDF content blocks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pdf_input: Option<BetaCapabilitySupport>,
    /// Whether the model supports structured output / JSON mode / strict tool schemas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub structured_outputs: Option<BetaCapabilitySupport>,
    /// Thinking capability and supported type configurations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thinking: Option<BetaThinkingCapability>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

/// Beta model information with extended capabilities.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaModelInfo {
    /// Unique model identifier.
    pub id: String,
    /// A human-readable name for the model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// RFC 3339 datetime string representing the time at which the model was released.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Object type. For Models, this is always "model".
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub object_type: Option<String>,
    /// Model capability information.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<BetaModelCapabilities>,
    /// Maximum input context window size in tokens for this model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_input_tokens: Option<u64>,
    /// Maximum value for the `max_tokens` parameter when using this model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u64>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

/// Parameters for listing beta models.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaModelListParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_id: Option<String>,
}

impl BetaModelListParams {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn with_before_id(mut self, before_id: impl Into<String>) -> Self {
        self.before_id = Some(before_id.into());
        self
    }

    pub fn with_after_id(mut self, after_id: impl Into<String>) -> Self {
        self.after_id = Some(after_id.into());
        self
    }
}

/// Paginated list of beta model info.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaModelListResponse {
    #[serde(default)]
    pub data: Vec<BetaModelInfo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_more: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_id: Option<String>,
}
