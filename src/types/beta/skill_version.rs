use serde::{Deserialize, Serialize};

use super::skill::BetaSkillMultipartFile;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BetaSkillVersionCreateParams {
    pub files: Vec<BetaSkillMultipartFile>,
}

impl BetaSkillVersionCreateParams {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_file(mut self, file: BetaSkillMultipartFile) -> Self {
        self.files.push(file);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct BetaSkillVersionListParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

impl BetaSkillVersionListParams {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_page(mut self, page: impl Into<String>) -> Self {
        self.page = Some(page.into());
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
        pairs
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaSkillVersion {
    pub id: String,
    pub created_at: String,
    pub description: String,
    pub directory: String,
    pub name: String,
    pub skill_id: String,
    #[serde(rename = "type", alias = "object")]
    pub object: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaSkillVersionDeleted {
    pub id: String,
    #[serde(rename = "type", alias = "object")]
    pub object: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(bound(
    serialize = "T: Serialize",
    deserialize = "T: serde::de::DeserializeOwned"
))]
pub struct BetaSkillVersionListResponse<T = BetaSkillVersion> {
    #[serde(default)]
    pub data: Vec<T>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_more: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_page: Option<String>,
}
