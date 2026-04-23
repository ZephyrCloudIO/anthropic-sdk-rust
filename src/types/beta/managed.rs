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
pub struct BetaManagedAgentsAgent {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaEnvironment {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaManagedAgentsSession {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<String>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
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
    pub name: Option<String>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaManagedAgentsCredential {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vault_id: Option<String>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaManagedAgentsMemoryStore {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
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
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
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
    pub memory_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation: Option<String>,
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
    pub external_id: Option<String>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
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
