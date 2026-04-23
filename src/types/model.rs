use core::fmt;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Model {
    Claude3Opus20240229,
    Claude3Sonnet20240229,
    Claude3Haiku20240307,
    Claude35Sonnet20240620,
    Claude35Sonnet20241022,
    Claude37Sonnet20250219,
    Claude4Opus,
    #[default]
    Claude4Sonnet,
    Claude4Opus20250514,
    ClaudeOpus40,
    ClaudeOpus41,
    ClaudeOpus45,
    ClaudeOpus46,
    ClaudeOpus47,
    ClaudeOpus420250514,
    ClaudeOpus4120250805,
    ClaudeOpus4520251101,
    ClaudeSonnet40,
    ClaudeSonnet45,
    ClaudeSonnet46,
    ClaudeSonnet420250514,
    ClaudeSonnet4520250929,
    ClaudeHaiku45,
    ClaudeHaiku4520251001,
    ClaudeMythosPreview,
    Other(String),
}

impl fmt::Display for Model {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Model {
    fn from_known_str(value: &str) -> Option<Self> {
        match value {
            "claude-3-opus-20240229" => Some(Self::Claude3Opus20240229),
            "claude-3-sonnet-20240229" => Some(Self::Claude3Sonnet20240229),
            "claude-3-haiku-20240307" => Some(Self::Claude3Haiku20240307),
            "claude-3-5-sonnet-20240620" => Some(Self::Claude35Sonnet20240620),
            "claude-3-5-sonnet-20241022" => Some(Self::Claude35Sonnet20241022),
            "claude-3-7-sonnet-20250219" => Some(Self::Claude37Sonnet20250219),
            "claude-4-opus" => Some(Self::Claude4Opus),
            "claude-4-sonnet" => Some(Self::Claude4Sonnet),
            "claude-4-opus-20250514" => Some(Self::Claude4Opus20250514),
            "claude-opus-4-0" => Some(Self::ClaudeOpus40),
            "claude-opus-4-1" => Some(Self::ClaudeOpus41),
            "claude-opus-4-5" => Some(Self::ClaudeOpus45),
            "claude-opus-4-6" => Some(Self::ClaudeOpus46),
            "claude-opus-4-7" => Some(Self::ClaudeOpus47),
            "claude-opus-4-20250514" => Some(Self::ClaudeOpus420250514),
            "claude-opus-4-1-20250805" => Some(Self::ClaudeOpus4120250805),
            "claude-opus-4-5-20251101" => Some(Self::ClaudeOpus4520251101),
            "claude-sonnet-4-0" => Some(Self::ClaudeSonnet40),
            "claude-sonnet-4-5" => Some(Self::ClaudeSonnet45),
            "claude-sonnet-4-6" => Some(Self::ClaudeSonnet46),
            "claude-sonnet-4-20250514" => Some(Self::ClaudeSonnet420250514),
            "claude-sonnet-4-5-20250929" => Some(Self::ClaudeSonnet4520250929),
            "claude-haiku-4-5" => Some(Self::ClaudeHaiku45),
            "claude-haiku-4-5-20251001" => Some(Self::ClaudeHaiku4520251001),
            "claude-mythos-preview" => Some(Self::ClaudeMythosPreview),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Self::Claude3Opus20240229 => "claude-3-opus-20240229",
            Self::Claude3Sonnet20240229 => "claude-3-sonnet-20240229",
            Self::Claude3Haiku20240307 => "claude-3-haiku-20240307",
            Self::Claude35Sonnet20240620 => "claude-3-5-sonnet-20240620",
            Self::Claude35Sonnet20241022 => "claude-3-5-sonnet-20241022",
            Self::Claude37Sonnet20250219 => "claude-3-7-sonnet-20250219",
            Self::Claude4Opus => "claude-4-opus",
            Self::Claude4Sonnet => "claude-4-sonnet",
            Self::Claude4Opus20250514 => "claude-4-opus-20250514",
            Self::ClaudeOpus40 => "claude-opus-4-0",
            Self::ClaudeOpus41 => "claude-opus-4-1",
            Self::ClaudeOpus45 => "claude-opus-4-5",
            Self::ClaudeOpus46 => "claude-opus-4-6",
            Self::ClaudeOpus47 => "claude-opus-4-7",
            Self::ClaudeOpus420250514 => "claude-opus-4-20250514",
            Self::ClaudeOpus4120250805 => "claude-opus-4-1-20250805",
            Self::ClaudeOpus4520251101 => "claude-opus-4-5-20251101",
            Self::ClaudeSonnet40 => "claude-sonnet-4-0",
            Self::ClaudeSonnet45 => "claude-sonnet-4-5",
            Self::ClaudeSonnet46 => "claude-sonnet-4-6",
            Self::ClaudeSonnet420250514 => "claude-sonnet-4-20250514",
            Self::ClaudeSonnet4520250929 => "claude-sonnet-4-5-20250929",
            Self::ClaudeHaiku45 => "claude-haiku-4-5",
            Self::ClaudeHaiku4520251001 => "claude-haiku-4-5-20251001",
            Self::ClaudeMythosPreview => "claude-mythos-preview",
            Self::Other(value) => value.as_str(),
        }
    }

    pub fn is_known(&self) -> bool {
        !matches!(self, Self::Other(_))
    }
}

impl From<String> for Model {
    fn from(value: String) -> Self {
        match Self::from_known_str(value.as_str()) {
            Some(model) => model,
            None => Self::Other(value),
        }
    }
}

impl From<&str> for Model {
    fn from(value: &str) -> Self {
        match Self::from_known_str(value) {
            Some(model) => model,
            None => Self::Other(value.to_owned()),
        }
    }
}

impl From<Model> for String {
    fn from(value: Model) -> Self {
        match value {
            Model::Other(value) => value,
            known => known.as_str().to_owned(),
        }
    }
}

impl Serialize for Model {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Model {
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
pub enum ModelObjectType {
    #[default]
    Model,
    Other(String),
}

impl ModelObjectType {
    fn from_known_str(value: &str) -> Option<Self> {
        match value {
            "model" => Some(Self::Model),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Self::Model => "model",
            Self::Other(value) => value.as_str(),
        }
    }
}

impl From<String> for ModelObjectType {
    fn from(value: String) -> Self {
        match Self::from_known_str(value.as_str()) {
            Some(kind) => kind,
            None => Self::Other(value),
        }
    }
}

impl From<&str> for ModelObjectType {
    fn from(value: &str) -> Self {
        match Self::from_known_str(value) {
            Some(kind) => kind,
            None => Self::Other(value.to_owned()),
        }
    }
}

impl Serialize for ModelObjectType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ModelObjectType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Ok(Self::from(raw))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ModelCapabilitySupport {
    #[serde(default)]
    pub supported: bool,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ModelContextManagementCapability {
    #[serde(default)]
    pub clear_thinking_20251015: ModelCapabilitySupport,
    #[serde(default)]
    pub clear_tool_uses_20250919: ModelCapabilitySupport,
    #[serde(default)]
    pub compact_20260112: ModelCapabilitySupport,
    #[serde(default)]
    pub supported: bool,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ModelEffortCapability {
    #[serde(default)]
    pub high: ModelCapabilitySupport,
    #[serde(default)]
    pub low: ModelCapabilitySupport,
    #[serde(default)]
    pub max: ModelCapabilitySupport,
    #[serde(default)]
    pub medium: ModelCapabilitySupport,
    #[serde(default)]
    pub supported: bool,
    #[serde(default)]
    pub xhigh: ModelCapabilitySupport,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ModelThinkingTypes {
    #[serde(default)]
    pub adaptive: ModelCapabilitySupport,
    #[serde(default)]
    pub enabled: ModelCapabilitySupport,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ModelThinkingCapability {
    #[serde(default)]
    pub supported: bool,
    #[serde(default)]
    pub types: ModelThinkingTypes,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ModelCapabilities {
    #[serde(default)]
    pub batch: ModelCapabilitySupport,
    #[serde(default)]
    pub citations: ModelCapabilitySupport,
    #[serde(default)]
    pub code_execution: ModelCapabilitySupport,
    #[serde(default)]
    pub context_management: ModelContextManagementCapability,
    #[serde(default)]
    pub effort: ModelEffortCapability,
    #[serde(default)]
    pub image_input: ModelCapabilitySupport,
    #[serde(default)]
    pub pdf_input: ModelCapabilitySupport,
    #[serde(default)]
    pub structured_outputs: ModelCapabilitySupport,
    #[serde(default)]
    pub thinking: ModelThinkingCapability,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ModelInfo {
    pub id: String,
    #[serde(default)]
    pub capabilities: ModelCapabilities,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub display_name: String,
    #[serde(default)]
    pub max_input_tokens: i64,
    #[serde(default)]
    pub max_tokens: i64,
    #[serde(default, rename = "type")]
    pub object: ModelObjectType,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ModelListResponse {
    #[serde(default)]
    pub data: Vec<ModelInfo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_more: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_id: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[cfg(test)]
mod tests {
    use super::Model;

    #[test]
    fn known_models_round_trip_across_conversions() {
        let cases = [
            ("claude-3-opus-20240229", Model::Claude3Opus20240229),
            ("claude-3-sonnet-20240229", Model::Claude3Sonnet20240229),
            ("claude-3-haiku-20240307", Model::Claude3Haiku20240307),
            ("claude-3-5-sonnet-20241022", Model::Claude35Sonnet20241022),
            ("claude-3-7-sonnet-20250219", Model::Claude37Sonnet20250219),
            ("claude-4-sonnet", Model::Claude4Sonnet),
            ("claude-4-opus-20250514", Model::Claude4Opus20250514),
            ("claude-opus-4-20250514", Model::ClaudeOpus420250514),
            ("claude-opus-4-5", Model::ClaudeOpus45),
            ("claude-opus-4-7", Model::ClaudeOpus47),
            ("claude-sonnet-4-5", Model::ClaudeSonnet45),
            ("claude-sonnet-4-6", Model::ClaudeSonnet46),
            ("claude-haiku-4-5", Model::ClaudeHaiku45),
            ("claude-haiku-4-5-20251001", Model::ClaudeHaiku4520251001),
            ("claude-mythos-preview", Model::ClaudeMythosPreview),
        ];

        for (raw, expected) in cases {
            let model = Model::from(raw);
            assert_eq!(model, expected);
            assert_eq!(model.as_str(), raw);
            assert_eq!(String::from(model.clone()), raw);
            assert!(model.is_known());
        }
    }

    #[test]
    fn unknown_model_preserves_original_string() {
        let raw = "claude-next-9999";
        let model = Model::from(raw);
        assert_eq!(model, Model::Other(raw.to_owned()));
        assert_eq!(model.as_str(), raw);
        assert_eq!(String::from(model), raw);
    }

    #[test]
    fn serde_round_trip_for_known_and_unknown_models() {
        let known = Model::ClaudeSonnet4520250929;
        let known_json = serde_json::to_string(&known).expect("serialize known model");
        assert_eq!(known_json, "\"claude-sonnet-4-5-20250929\"");
        let known_parsed: Model =
            serde_json::from_str(&known_json).expect("deserialize known model");
        assert_eq!(known_parsed, known);

        let unknown_json = "\"claude-future-1\"";
        let unknown: Model = serde_json::from_str(unknown_json).expect("deserialize unknown model");
        assert_eq!(unknown, Model::Other("claude-future-1".to_owned()));
        let unknown_serialized = serde_json::to_string(&unknown).expect("serialize unknown model");
        assert_eq!(unknown_serialized, unknown_json);
    }
}
