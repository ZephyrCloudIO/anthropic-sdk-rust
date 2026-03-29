use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::types::shared::ApiError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BetaSkillMultipartFile {
    pub data: Vec<u8>,
    pub filename: String,
    pub content_type: Option<String>,
}

impl BetaSkillMultipartFile {
    pub fn new(data: impl Into<Vec<u8>>) -> Self {
        Self {
            data: data.into(),
            filename: "anonymous_file".to_string(),
            content_type: None,
        }
    }

    pub fn with_filename(mut self, filename: impl Into<String>) -> Self {
        self.filename = filename.into();
        self
    }

    pub fn with_content_type(mut self, content_type: impl Into<String>) -> Self {
        self.content_type = Some(content_type.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BetaSkillCreateParams {
    pub display_title: Option<String>,
    pub files: Vec<BetaSkillMultipartFile>,
}

impl BetaSkillCreateParams {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_display_title(mut self, display_title: impl Into<String>) -> Self {
        self.display_title = Some(display_title.into());
        self
    }

    pub fn with_file(mut self, file: BetaSkillMultipartFile) -> Self {
        self.files.push(file);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum BetaSkillSourceFilter {
    Custom,
    Anthropic,
    Other(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct BetaSkillListParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<BetaSkillSourceFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

impl BetaSkillListParams {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_page(mut self, page: impl Into<String>) -> Self {
        self.page = Some(page.into());
        self
    }

    pub fn with_source(mut self, source: BetaSkillSourceFilter) -> Self {
        self.source = Some(source);
        self
    }

    pub fn with_limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(page) = self.page.as_deref() {
            pairs.push(("page".to_string(), page.to_string()));
        }
        if let Some(limit) = self.limit {
            pairs.push(("limit".to_string(), limit.to_string()));
        }
        if let Some(source) = &self.source {
            let value = match source {
                BetaSkillSourceFilter::Custom => "custom",
                BetaSkillSourceFilter::Anthropic => "anthropic",
                BetaSkillSourceFilter::Other(value) => value.as_str(),
            };
            pairs.push(("source".to_string(), value.to_string()));
        }
        pairs
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaSkill {
    pub id: String,
    pub created_at: String,
    pub display_title: String,
    pub latest_version: String,
    pub source: String,
    #[serde(rename = "type", alias = "object")]
    pub object: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaSkillDeleted {
    pub id: String,
    #[serde(rename = "type", alias = "object")]
    pub object: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(bound(
    serialize = "T: Serialize",
    deserialize = "T: serde::de::DeserializeOwned"
))]
pub struct BetaSkillListResponse<T = BetaSkill> {
    #[serde(default)]
    pub data: Vec<T>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_more: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_page: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaSkillInvokeRequest {
    pub skill_id: String,
    #[serde(default)]
    pub input: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaSkillInvokeResponse {
    pub skill_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ApiError>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
}
