use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::HashMap;

pub trait BetaQueryParams {
    fn query_pairs(&self) -> Vec<(String, String)>;
}

impl BetaQueryParams for () {
    fn query_pairs(&self) -> Vec<(String, String)> {
        Vec::new()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BetaCursorListParams {
    pub limit: Option<u32>,
    pub page: Option<String>,
    pub include_archived: Option<bool>,
    pub order: Option<String>,
    pub created_at_gt: Option<String>,
    pub created_at_gte: Option<String>,
    pub created_at_lt: Option<String>,
    pub created_at_lte: Option<String>,
    pub extra: Vec<(String, String)>,
}

impl BetaCursorListParams {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn with_page(mut self, page: impl Into<String>) -> Self {
        self.page = Some(page.into());
        self
    }

    pub fn include_archived(mut self, include_archived: bool) -> Self {
        self.include_archived = Some(include_archived);
        self
    }

    pub fn with_order(mut self, order: impl Into<String>) -> Self {
        self.order = Some(order.into());
        self
    }

    pub fn with_query(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.extra.push((key.into(), value.into()));
        self
    }
}

impl BetaQueryParams for BetaCursorListParams {
    fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(limit) = self.limit {
            pairs.push(("limit".to_owned(), limit.to_string()));
        }
        if let Some(page) = self.page.as_deref() {
            pairs.push(("page".to_owned(), page.to_owned()));
        }
        if let Some(include_archived) = self.include_archived {
            pairs.push(("include_archived".to_owned(), include_archived.to_string()));
        }
        if let Some(order) = self.order.as_deref() {
            pairs.push(("order".to_owned(), order.to_owned()));
        }
        if let Some(value) = self.created_at_gt.as_deref() {
            pairs.push(("created_at[gt]".to_owned(), value.to_owned()));
        }
        if let Some(value) = self.created_at_gte.as_deref() {
            pairs.push(("created_at[gte]".to_owned(), value.to_owned()));
        }
        if let Some(value) = self.created_at_lt.as_deref() {
            pairs.push(("created_at[lt]".to_owned(), value.to_owned()));
        }
        if let Some(value) = self.created_at_lte.as_deref() {
            pairs.push(("created_at[lte]".to_owned(), value.to_owned()));
        }
        pairs.extend(self.extra.iter().cloned());
        pairs
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BetaMemoryListParams {
    pub limit: Option<u32>,
    pub page: Option<String>,
    pub depth: Option<u32>,
    pub order: Option<String>,
    pub order_by: Option<String>,
    pub path_prefix: Option<String>,
    pub view: Option<String>,
}

impl BetaQueryParams for BetaMemoryListParams {
    fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(limit) = self.limit {
            pairs.push(("limit".to_owned(), limit.to_string()));
        }
        if let Some(page) = self.page.as_deref() {
            pairs.push(("page".to_owned(), page.to_owned()));
        }
        if let Some(depth) = self.depth {
            pairs.push(("depth".to_owned(), depth.to_string()));
        }
        if let Some(order) = self.order.as_deref() {
            pairs.push(("order".to_owned(), order.to_owned()));
        }
        if let Some(order_by) = self.order_by.as_deref() {
            pairs.push(("order_by".to_owned(), order_by.to_owned()));
        }
        if let Some(path_prefix) = self.path_prefix.as_deref() {
            pairs.push(("path_prefix".to_owned(), path_prefix.to_owned()));
        }
        if let Some(view) = self.view.as_deref() {
            pairs.push(("view".to_owned(), view.to_owned()));
        }
        pairs
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BetaMemoryVersionListParams {
    pub limit: Option<u32>,
    pub page: Option<String>,
    pub api_key_id: Option<String>,
    pub memory_id: Option<String>,
    pub session_id: Option<String>,
    pub operation: Option<String>,
    pub view: Option<String>,
    pub created_at_gte: Option<String>,
    pub created_at_lte: Option<String>,
}

impl BetaQueryParams for BetaMemoryVersionListParams {
    fn query_pairs(&self) -> Vec<(String, String)> {
        let mut params = BetaCursorListParams::new();
        params.limit = self.limit;
        params.page.clone_from(&self.page);
        params.created_at_gte.clone_from(&self.created_at_gte);
        params.created_at_lte.clone_from(&self.created_at_lte);
        let mut pairs = params.query_pairs();
        for (key, value) in [
            ("api_key_id", self.api_key_id.as_deref()),
            ("memory_id", self.memory_id.as_deref()),
            ("session_id", self.session_id.as_deref()),
            ("operation", self.operation.as_deref()),
            ("view", self.view.as_deref()),
        ] {
            if let Some(value) = value {
                pairs.push((key.to_owned(), value.to_owned()));
            }
        }
        pairs
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaPageResponse<T> {
    #[serde(default)]
    pub data: Vec<T>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_more: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_page: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaNamedResourceParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, Value>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaDeletedResource {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaManagedAgentsObject {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived_at: Option<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<Value>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaManagedAgentsAgent {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mcp_servers: Vec<Value>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skills: Vec<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<Value>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<i64>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaEnvironment {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaManagedAgentsSession {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub environment_id: Option<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resources: Vec<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stats: Option<Value>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_profile_id: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub vault_ids: Vec<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaManagedAgentsSessionEventUnion {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub processed_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_use_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deny_message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_tool_use_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_error: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcp_server_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evaluated_permission: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcp_tool_use_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_reason: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_request_start_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_usage: Option<Value>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

pub type BetaManagedAgentsStreamSessionEventsUnion = BetaManagedAgentsSessionEventUnion;
pub type BetaManagedAgentsSendSessionEventsDataUnion = BetaManagedAgentsSessionEventUnion;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaManagedAgentsSendSessionEvents {
    #[serde(default)]
    pub data: Vec<BetaManagedAgentsSendSessionEventsDataUnion>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaManagedAgentsVault {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaManagedAgentsCredential {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vault_id: Option<String>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaManagedAgentsMemoryStore {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, Value>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaMemoryStoreNewParams {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaMemoryStoreUpdateParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaManagedAgentsMemory {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_size_bytes: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_store_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_version_id: Option<String>,
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaMemoryStoreMemoryParams {
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(default, skip_serializing)]
    pub view: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub precondition: Option<Value>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaManagedAgentsMemoryVersion {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_size_bytes: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaManagedAgentsResource {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaManagedAgentsFileResource {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    pub file_id: String,
    pub mount_path: String,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaManagedAgentsFileResourceParams {
    pub file_id: String,
    #[serde(rename = "type", default = "default_file_resource_type")]
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mount_path: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

impl BetaManagedAgentsFileResourceParams {
    pub fn new(file_id: impl Into<String>) -> Self {
        Self {
            file_id: file_id.into(),
            kind: default_file_resource_type(),
            mount_path: None,
            extra: Map::new(),
        }
    }
}

fn default_file_resource_type() -> String {
    "file".to_owned()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaUserProfile {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, Value>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trust_grants: Vec<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaUserProfileParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaUserProfileEnrollmentUrl {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

// Flexible aliases for generated managed-agent SDK surface that does not yet
// have a dedicated Rust shape. These keep public type names aligned with the Go
// SDK while preserving serde round-trip behavior and unknown fields.
pub type BetaManagedAgentsAgentSkillUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentToolUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentToolUnionConfigs = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentToolUnionDefaultConfig = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentToolUnionDefaultConfigPermissionPolicy = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentType = String;
pub type BetaManagedAgentsAgentToolConfig = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentToolConfigName = String;
pub type BetaManagedAgentsAgentToolConfigPermissionPolicyUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentToolConfigParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentToolConfigParamsName = String;
pub type BetaManagedAgentsAgentToolConfigParamsPermissionPolicyUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentToolsetDefaultConfig = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentToolsetDefaultConfigPermissionPolicyUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentToolsetDefaultConfigParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentToolsetDefaultConfigParamsPermissionPolicyUnion =
    BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentToolset20260401 = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentToolset20260401Type = String;
pub type BetaManagedAgentsAgentToolset20260401Params = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentToolset20260401ParamsType = String;
pub type BetaManagedAgentsAlwaysAllowPolicy = BetaManagedAgentsObject;
pub type BetaManagedAgentsAlwaysAllowPolicyType = String;
pub type BetaManagedAgentsAlwaysAllowPolicyParam = BetaManagedAgentsObject;
pub type BetaManagedAgentsAlwaysAskPolicy = BetaManagedAgentsObject;
pub type BetaManagedAgentsAlwaysAskPolicyType = String;
pub type BetaManagedAgentsAlwaysAskPolicyParam = BetaManagedAgentsObject;
pub type BetaManagedAgentsAnthropicSkill = BetaManagedAgentsObject;
pub type BetaManagedAgentsAnthropicSkillType = String;
pub type BetaManagedAgentsAnthropicSkillParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsAnthropicSkillParamsType = String;
pub type BetaManagedAgentsCustomSkill = BetaManagedAgentsObject;
pub type BetaManagedAgentsCustomSkillType = String;
pub type BetaManagedAgentsCustomSkillParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsCustomSkillParamsType = String;
pub type BetaManagedAgentsCustomTool = BetaManagedAgentsObject;
pub type BetaManagedAgentsCustomToolType = String;
pub type BetaManagedAgentsCustomToolInputSchema = BetaManagedAgentsObject;
pub type BetaManagedAgentsCustomToolInputSchemaType = String;
pub type BetaManagedAgentsCustomToolInputSchemaParam = BetaManagedAgentsObject;
pub type BetaManagedAgentsCustomToolParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsCustomToolParamsType = String;
pub type BetaManagedAgentsMCPServerURLDefinition = BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPServerURLDefinitionType = String;
pub type BetaManagedAgentsMCPToolConfig = BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPToolConfigPermissionPolicyUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPToolConfigParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPToolConfigParamsPermissionPolicyUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPToolset = BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPToolsetType = String;
pub type BetaManagedAgentsMCPToolsetDefaultConfig = BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPToolsetDefaultConfigPermissionPolicyUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPToolsetDefaultConfigParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPToolsetDefaultConfigParamsPermissionPolicyUnion =
    BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPToolsetParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPToolsetParamsType = String;
pub type BetaManagedAgentsModel = BetaManagedAgentsObject;
pub type BetaManagedAgentsModelConfig = BetaManagedAgentsObject;
pub type BetaManagedAgentsModelConfigSpeed = String;
pub type BetaManagedAgentsModelConfigParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsModelConfigParamsSpeed = String;
pub type BetaManagedAgentsSkillParamsUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsURLMCPServerParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsURLMCPServerParamsType = String;
pub type BetaAgentNewParams = BetaManagedAgentsObject;
pub type BetaAgentNewParamsToolUnion = BetaManagedAgentsObject;
pub type BetaAgentGetParams = BetaManagedAgentsObject;
pub type BetaAgentUpdateParams = BetaManagedAgentsObject;
pub type BetaAgentUpdateParamsToolUnion = BetaManagedAgentsObject;
pub type BetaAgentListParams = BetaCursorListParams;
pub type BetaAgentArchiveParams = BetaManagedAgentsObject;
pub type BetaCloudConfig = BetaManagedAgentsObject;
pub type BetaCloudConfigNetworkingUnion = BetaManagedAgentsObject;
pub type BetaCloudConfigParams = BetaManagedAgentsObject;
pub type BetaCloudConfigParamsNetworkingUnion = BetaManagedAgentsObject;
pub type BetaEnvironmentDeleteResponse = BetaDeletedResource;
pub type BetaLimitedNetwork = BetaManagedAgentsObject;
pub type BetaLimitedNetworkParams = BetaManagedAgentsObject;
pub type BetaPackages = BetaManagedAgentsObject;
pub type BetaPackagesType = String;
pub type BetaPackagesParams = BetaManagedAgentsObject;
pub type BetaPackagesParamsType = String;
pub type BetaUnrestrictedNetwork = BetaManagedAgentsObject;
pub type BetaUnrestrictedNetworkParam = BetaManagedAgentsObject;
pub type BetaEnvironmentNewParams = BetaManagedAgentsObject;
pub type BetaEnvironmentGetParams = BetaManagedAgentsObject;
pub type BetaEnvironmentUpdateParams = BetaManagedAgentsObject;
pub type BetaEnvironmentListParams = BetaCursorListParams;
pub type BetaEnvironmentDeleteParams = BetaManagedAgentsObject;
pub type BetaEnvironmentArchiveParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentParamsType = String;
pub type BetaManagedAgentsBranchCheckout = BetaManagedAgentsObject;
pub type BetaManagedAgentsBranchCheckoutType = String;
pub type BetaManagedAgentsBranchCheckoutParam = BetaManagedAgentsObject;
pub type BetaManagedAgentsCacheCreationUsage = BetaManagedAgentsObject;
pub type BetaManagedAgentsCommitCheckout = BetaManagedAgentsObject;
pub type BetaManagedAgentsCommitCheckoutType = String;
pub type BetaManagedAgentsCommitCheckoutParam = BetaManagedAgentsObject;
pub type BetaManagedAgentsDeletedSession = BetaDeletedResource;
pub type BetaManagedAgentsDeletedSessionType = String;
pub type BetaManagedAgentsFileResourceParamsType = String;
pub type BetaManagedAgentsGitHubRepositoryResourceParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsGitHubRepositoryResourceParamsType = String;
pub type BetaManagedAgentsGitHubRepositoryResourceParamsCheckoutUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsMemoryStoreResourceParam = BetaManagedAgentsObject;
pub type BetaManagedAgentsMemoryStoreResourceParamType = String;
pub type BetaManagedAgentsMemoryStoreResourceParamAccess = String;
pub type BetaManagedAgentsSessionStatus = String;
pub type BetaManagedAgentsSessionType = String;
pub type BetaManagedAgentsSessionAgent = BetaManagedAgentsObject;
pub type BetaManagedAgentsSessionAgentSkillUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsSessionAgentToolUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsSessionAgentToolUnionConfigs = BetaManagedAgentsObject;
pub type BetaManagedAgentsSessionAgentToolUnionDefaultConfig = BetaManagedAgentsObject;
pub type BetaManagedAgentsSessionAgentToolUnionDefaultConfigPermissionPolicy =
    BetaManagedAgentsObject;
pub type BetaManagedAgentsSessionAgentType = String;
pub type BetaManagedAgentsSessionStats = BetaManagedAgentsObject;
pub type BetaManagedAgentsSessionUsage = BetaManagedAgentsObject;
pub type BetaSessionNewParams = BetaManagedAgentsObject;
pub type BetaSessionNewParamsAgentUnion = BetaManagedAgentsObject;
pub type BetaSessionNewParamsResourceUnion = BetaManagedAgentsObject;
pub type BetaSessionGetParams = BetaManagedAgentsObject;
pub type BetaSessionUpdateParams = BetaManagedAgentsObject;
pub type BetaSessionListParams = BetaCursorListParams;
pub type BetaSessionListParamsOrder = String;
pub type BetaSessionDeleteParams = BetaManagedAgentsObject;
pub type BetaSessionArchiveParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsDeleteSessionResource = BetaDeletedResource;
pub type BetaManagedAgentsDeleteSessionResourceType = String;
pub type BetaManagedAgentsFileResourceType = String;
pub type BetaManagedAgentsGitHubRepositoryResource = BetaManagedAgentsObject;
pub type BetaManagedAgentsGitHubRepositoryResourceType = String;
pub type BetaManagedAgentsGitHubRepositoryResourceCheckoutUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsMemoryStoreResource = BetaManagedAgentsObject;
pub type BetaManagedAgentsMemoryStoreResourceType = String;
pub type BetaManagedAgentsMemoryStoreResourceAccess = String;
pub type BetaManagedAgentsSessionResourceUnion = BetaManagedAgentsObject;
pub type BetaSessionResourceGetResponseUnion = BetaManagedAgentsObject;
pub type BetaSessionResourceUpdateResponseUnion = BetaManagedAgentsObject;
pub type BetaSessionResourceGetParams = BetaManagedAgentsObject;
pub type BetaSessionResourceUpdateParams = BetaManagedAgentsObject;
pub type BetaSessionResourceListParams = BetaCursorListParams;
pub type BetaSessionResourceDeleteParams = BetaManagedAgentsObject;
pub type BetaSessionResourceAddParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentCustomToolUseEvent = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentCustomToolUseEventType = String;
pub type BetaManagedAgentsAgentMCPToolResultEvent = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentMCPToolResultEventType = String;
pub type BetaManagedAgentsAgentMCPToolResultEventContentUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentMCPToolResultEventContentUnionSource = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentMCPToolUseEvent = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentMCPToolUseEventType = String;
pub type BetaManagedAgentsAgentMCPToolUseEventEvaluatedPermission = String;
pub type BetaManagedAgentsAgentMessageEvent = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentMessageEventType = String;
pub type BetaManagedAgentsAgentThinkingEvent = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentThinkingEventType = String;
pub type BetaManagedAgentsAgentThreadContextCompactedEvent = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentThreadContextCompactedEventType = String;
pub type BetaManagedAgentsAgentToolResultEvent = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentToolResultEventType = String;
pub type BetaManagedAgentsAgentToolResultEventContentUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentToolResultEventContentUnionSource = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentToolUseEvent = BetaManagedAgentsObject;
pub type BetaManagedAgentsAgentToolUseEventType = String;
pub type BetaManagedAgentsAgentToolUseEventEvaluatedPermission = String;
pub type BetaManagedAgentsBase64DocumentSource = BetaManagedAgentsObject;
pub type BetaManagedAgentsBase64DocumentSourceType = String;
pub type BetaManagedAgentsBase64DocumentSourceParam = BetaManagedAgentsObject;
pub type BetaManagedAgentsBase64ImageSource = BetaManagedAgentsObject;
pub type BetaManagedAgentsBase64ImageSourceType = String;
pub type BetaManagedAgentsBase64ImageSourceParam = BetaManagedAgentsObject;
pub type BetaManagedAgentsBillingError = BetaManagedAgentsObject;
pub type BetaManagedAgentsBillingErrorRetryStatusUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsBillingErrorType = String;
pub type BetaManagedAgentsDocumentBlock = BetaManagedAgentsObject;
pub type BetaManagedAgentsDocumentBlockSourceUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsDocumentBlockType = String;
pub type BetaManagedAgentsDocumentBlockParam = BetaManagedAgentsObject;
pub type BetaManagedAgentsDocumentBlockSourceUnionParam = BetaManagedAgentsObject;
pub type BetaManagedAgentsEventParamsUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsFileDocumentSource = BetaManagedAgentsObject;
pub type BetaManagedAgentsFileDocumentSourceType = String;
pub type BetaManagedAgentsFileDocumentSourceParam = BetaManagedAgentsObject;
pub type BetaManagedAgentsFileImageSource = BetaManagedAgentsObject;
pub type BetaManagedAgentsFileImageSourceType = String;
pub type BetaManagedAgentsFileImageSourceParam = BetaManagedAgentsObject;
pub type BetaManagedAgentsImageBlock = BetaManagedAgentsObject;
pub type BetaManagedAgentsImageBlockSourceUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsImageBlockType = String;
pub type BetaManagedAgentsImageBlockParam = BetaManagedAgentsObject;
pub type BetaManagedAgentsImageBlockSourceUnionParam = BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPAuthenticationFailedError = BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPAuthenticationFailedErrorRetryStatusUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPAuthenticationFailedErrorType = String;
pub type BetaManagedAgentsMCPConnectionFailedError = BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPConnectionFailedErrorRetryStatusUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPConnectionFailedErrorType = String;
pub type BetaManagedAgentsModelOverloadedError = BetaManagedAgentsObject;
pub type BetaManagedAgentsModelOverloadedErrorRetryStatusUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsModelOverloadedErrorType = String;
pub type BetaManagedAgentsModelRateLimitedError = BetaManagedAgentsObject;
pub type BetaManagedAgentsModelRateLimitedErrorRetryStatusUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsModelRateLimitedErrorType = String;
pub type BetaManagedAgentsModelRequestFailedError = BetaManagedAgentsObject;
pub type BetaManagedAgentsModelRequestFailedErrorRetryStatusUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsModelRequestFailedErrorType = String;
pub type BetaManagedAgentsPlainTextDocumentSource = BetaManagedAgentsObject;
pub type BetaManagedAgentsPlainTextDocumentSourceMediaType = String;
pub type BetaManagedAgentsPlainTextDocumentSourceType = String;
pub type BetaManagedAgentsPlainTextDocumentSourceParam = BetaManagedAgentsObject;
pub type BetaManagedAgentsRetryStatusExhausted = BetaManagedAgentsObject;
pub type BetaManagedAgentsRetryStatusExhaustedType = String;
pub type BetaManagedAgentsRetryStatusRetrying = BetaManagedAgentsObject;
pub type BetaManagedAgentsRetryStatusRetryingType = String;
pub type BetaManagedAgentsRetryStatusTerminal = BetaManagedAgentsObject;
pub type BetaManagedAgentsRetryStatusTerminalType = String;
pub type BetaManagedAgentsSendSessionEventsDataUnionContent = BetaManagedAgentsObject;
pub type BetaManagedAgentsSessionDeletedEvent = BetaManagedAgentsObject;
pub type BetaManagedAgentsSessionDeletedEventType = String;
pub type BetaManagedAgentsSessionEndTurn = BetaManagedAgentsObject;
pub type BetaManagedAgentsSessionEndTurnType = String;
pub type BetaManagedAgentsSessionErrorEvent = BetaManagedAgentsObject;
pub type BetaManagedAgentsSessionErrorEventErrorUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsSessionErrorEventErrorUnionRetryStatus = String;
pub type BetaManagedAgentsSessionErrorEventType = String;
pub type BetaManagedAgentsSessionEventUnionContent = BetaManagedAgentsObject;
pub type BetaManagedAgentsSessionRequiresAction = BetaManagedAgentsObject;
pub type BetaManagedAgentsSessionRequiresActionType = String;
pub type BetaManagedAgentsSessionRetriesExhausted = BetaManagedAgentsObject;
pub type BetaManagedAgentsSessionRetriesExhaustedType = String;
pub type BetaManagedAgentsSessionStatusIdleEvent = BetaManagedAgentsObject;
pub type BetaManagedAgentsSessionStatusIdleEventStopReasonUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsSessionStatusIdleEventType = String;
pub type BetaManagedAgentsSessionStatusRescheduledEvent = BetaManagedAgentsObject;
pub type BetaManagedAgentsSessionStatusRescheduledEventType = String;
pub type BetaManagedAgentsSessionStatusRunningEvent = BetaManagedAgentsObject;
pub type BetaManagedAgentsSessionStatusRunningEventType = String;
pub type BetaManagedAgentsSessionStatusTerminatedEvent = BetaManagedAgentsObject;
pub type BetaManagedAgentsSessionStatusTerminatedEventType = String;
pub type BetaManagedAgentsSpanModelRequestEndEvent = BetaManagedAgentsObject;
pub type BetaManagedAgentsSpanModelRequestEndEventType = String;
pub type BetaManagedAgentsSpanModelRequestStartEvent = BetaManagedAgentsObject;
pub type BetaManagedAgentsSpanModelRequestStartEventType = String;
pub type BetaManagedAgentsSpanModelUsage = BetaManagedAgentsObject;
pub type BetaManagedAgentsSpanModelUsageSpeed = String;
pub type BetaManagedAgentsStreamSessionEventsUnionContent = BetaManagedAgentsObject;
pub type BetaManagedAgentsTextBlock = BetaManagedAgentsObject;
pub type BetaManagedAgentsTextBlockType = String;
pub type BetaManagedAgentsTextBlockParam = BetaManagedAgentsObject;
pub type BetaManagedAgentsUnknownError = BetaManagedAgentsObject;
pub type BetaManagedAgentsUnknownErrorRetryStatusUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsUnknownErrorType = String;
pub type BetaManagedAgentsURLDocumentSource = BetaManagedAgentsObject;
pub type BetaManagedAgentsURLDocumentSourceType = String;
pub type BetaManagedAgentsURLDocumentSourceParam = BetaManagedAgentsObject;
pub type BetaManagedAgentsURLImageSource = BetaManagedAgentsObject;
pub type BetaManagedAgentsURLImageSourceType = String;
pub type BetaManagedAgentsURLImageSourceParam = BetaManagedAgentsObject;
pub type BetaManagedAgentsUserCustomToolResultEvent = BetaManagedAgentsObject;
pub type BetaManagedAgentsUserCustomToolResultEventType = String;
pub type BetaManagedAgentsUserCustomToolResultEventContentUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsUserCustomToolResultEventContentUnionSource = BetaManagedAgentsObject;
pub type BetaManagedAgentsUserCustomToolResultEventParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsUserCustomToolResultEventParamsType = String;
pub type BetaManagedAgentsUserCustomToolResultEventParamsContentUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsUserInterruptEvent = BetaManagedAgentsObject;
pub type BetaManagedAgentsUserInterruptEventType = String;
pub type BetaManagedAgentsUserInterruptEventParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsUserInterruptEventParamsType = String;
pub type BetaManagedAgentsUserMessageEvent = BetaManagedAgentsObject;
pub type BetaManagedAgentsUserMessageEventContentUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsUserMessageEventContentUnionSource = BetaManagedAgentsObject;
pub type BetaManagedAgentsUserMessageEventType = String;
pub type BetaManagedAgentsUserMessageEventParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsUserMessageEventParamsContentUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsUserMessageEventParamsType = String;
pub type BetaManagedAgentsUserToolConfirmationEvent = BetaManagedAgentsObject;
pub type BetaManagedAgentsUserToolConfirmationEventResult = String;
pub type BetaManagedAgentsUserToolConfirmationEventType = String;
pub type BetaManagedAgentsUserToolConfirmationEventParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsUserToolConfirmationEventParamsResult = String;
pub type BetaManagedAgentsUserToolConfirmationEventParamsType = String;
pub type BetaSessionEventListParams = BetaCursorListParams;
pub type BetaSessionEventListParamsOrder = String;
pub type BetaSessionEventSendParams = BetaManagedAgentsObject;
pub type BetaSessionEventStreamParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsCredentialAuthUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsCredentialType = String;
pub type BetaManagedAgentsDeletedCredential = BetaDeletedResource;
pub type BetaManagedAgentsDeletedCredentialType = String;
pub type BetaManagedAgentsMCPOAuthAuthResponse = BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPOAuthAuthResponseType = String;
pub type BetaManagedAgentsMCPOAuthCreateParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPOAuthCreateParamsType = String;
pub type BetaManagedAgentsMCPOAuthRefreshParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPOAuthRefreshParamsTokenEndpointAuthUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPOAuthRefreshResponse = BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPOAuthRefreshResponseTokenEndpointAuthUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPOAuthRefreshUpdateParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPOAuthRefreshUpdateParamsTokenEndpointAuthUnion =
    BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPOAuthUpdateParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsMCPOAuthUpdateParamsType = String;
pub type BetaManagedAgentsStaticBearerAuthResponse = BetaManagedAgentsObject;
pub type BetaManagedAgentsStaticBearerAuthResponseType = String;
pub type BetaManagedAgentsStaticBearerCreateParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsStaticBearerCreateParamsType = String;
pub type BetaManagedAgentsStaticBearerUpdateParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsStaticBearerUpdateParamsType = String;
pub type BetaManagedAgentsTokenEndpointAuthBasicParam = BetaManagedAgentsObject;
pub type BetaManagedAgentsTokenEndpointAuthBasicParamType = String;
pub type BetaManagedAgentsTokenEndpointAuthBasicResponse = BetaManagedAgentsObject;
pub type BetaManagedAgentsTokenEndpointAuthBasicResponseType = String;
pub type BetaManagedAgentsTokenEndpointAuthBasicUpdateParam = BetaManagedAgentsObject;
pub type BetaManagedAgentsTokenEndpointAuthBasicUpdateParamType = String;
pub type BetaManagedAgentsTokenEndpointAuthNoneParam = BetaManagedAgentsObject;
pub type BetaManagedAgentsTokenEndpointAuthNoneParamType = String;
pub type BetaManagedAgentsTokenEndpointAuthNoneResponse = BetaManagedAgentsObject;
pub type BetaManagedAgentsTokenEndpointAuthNoneResponseType = String;
pub type BetaManagedAgentsTokenEndpointAuthPostParam = BetaManagedAgentsObject;
pub type BetaManagedAgentsTokenEndpointAuthPostParamType = String;
pub type BetaManagedAgentsTokenEndpointAuthPostResponse = BetaManagedAgentsObject;
pub type BetaManagedAgentsTokenEndpointAuthPostResponseType = String;
pub type BetaManagedAgentsTokenEndpointAuthPostUpdateParam = BetaManagedAgentsObject;
pub type BetaManagedAgentsTokenEndpointAuthPostUpdateParamType = String;
pub type BetaVaultCredentialNewParams = BetaManagedAgentsObject;
pub type BetaVaultCredentialNewParamsAuthUnion = BetaManagedAgentsObject;
pub type BetaVaultCredentialGetParams = BetaManagedAgentsObject;
pub type BetaVaultCredentialUpdateParams = BetaManagedAgentsObject;
pub type BetaVaultCredentialUpdateParamsAuthUnion = BetaManagedAgentsObject;
pub type BetaVaultCredentialListParams = BetaCursorListParams;
pub type BetaVaultCredentialDeleteParams = BetaManagedAgentsObject;
pub type BetaVaultCredentialArchiveParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsDeletedVault = BetaDeletedResource;
pub type BetaManagedAgentsDeletedVaultType = String;
pub type BetaManagedAgentsVaultType = String;
pub type BetaVaultNewParams = BetaManagedAgentsObject;
pub type BetaVaultGetParams = BetaManagedAgentsObject;
pub type BetaVaultUpdateParams = BetaManagedAgentsObject;
pub type BetaVaultListParams = BetaCursorListParams;
pub type BetaVaultDeleteParams = BetaManagedAgentsObject;
pub type BetaVaultArchiveParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsDeletedMemoryStore = BetaDeletedResource;
pub type BetaManagedAgentsDeletedMemoryStoreType = String;
pub type BetaManagedAgentsMemoryStoreType = String;
pub type BetaMemoryStoreGetParams = BetaManagedAgentsObject;
pub type BetaMemoryStoreListParams = BetaCursorListParams;
pub type BetaMemoryStoreDeleteParams = BetaManagedAgentsObject;
pub type BetaMemoryStoreArchiveParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsDeletedMemory = BetaDeletedResource;
pub type BetaManagedAgentsDeletedMemoryType = String;
pub type BetaManagedAgentsMemoryType = String;
pub type BetaManagedAgentsMemoryListItemUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsMemoryPrefix = BetaManagedAgentsObject;
pub type BetaManagedAgentsMemoryPrefixType = String;
pub type BetaManagedAgentsMemoryView = String;
pub type BetaManagedAgentsPreconditionParam = BetaManagedAgentsObject;
pub type BetaManagedAgentsPreconditionType = String;
pub type BetaMemoryStoreMemoryNewParams = BetaMemoryStoreMemoryParams;
pub type BetaMemoryStoreMemoryGetParams = BetaManagedAgentsObject;
pub type BetaMemoryStoreMemoryUpdateParams = BetaMemoryStoreMemoryParams;
pub type BetaMemoryStoreMemoryListParams = BetaMemoryListParams;
pub type BetaMemoryStoreMemoryListParamsOrder = String;
pub type BetaMemoryStoreMemoryDeleteParams = BetaManagedAgentsObject;
pub type BetaManagedAgentsActorUnion = BetaManagedAgentsObject;
pub type BetaManagedAgentsAPIActor = BetaManagedAgentsObject;
pub type BetaManagedAgentsAPIActorType = String;
pub type BetaManagedAgentsMemoryVersionType = String;
pub type BetaManagedAgentsMemoryVersionOperation = String;
pub type BetaManagedAgentsSessionActor = BetaManagedAgentsObject;
pub type BetaManagedAgentsSessionActorType = String;
pub type BetaManagedAgentsUserActor = BetaManagedAgentsObject;
pub type BetaManagedAgentsUserActorType = String;
pub type BetaMemoryStoreMemoryVersionGetParams = BetaManagedAgentsObject;
pub type BetaMemoryStoreMemoryVersionListParams = BetaMemoryVersionListParams;
pub type BetaMemoryStoreMemoryVersionRedactParams = BetaManagedAgentsObject;
pub type BetaUserProfileType = String;
pub type BetaUserProfileEnrollmentURL = BetaUserProfileEnrollmentUrl;
pub type BetaUserProfileEnrollmentURLType = String;
pub type BetaUserProfileTrustGrant = BetaManagedAgentsObject;
pub type BetaUserProfileTrustGrantStatus = String;
pub type BetaUserProfileNewParams = BetaManagedAgentsObject;
pub type BetaUserProfileGetParams = BetaManagedAgentsObject;
pub type BetaUserProfileUpdateParams = BetaManagedAgentsObject;
pub type BetaUserProfileListParams = BetaCursorListParams;
pub type BetaUserProfileListParamsOrder = String;
pub type BetaUserProfileNewEnrollmentURLParams = BetaManagedAgentsObject;
