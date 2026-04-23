use serde::Deserialize;
use serde::{Deserializer, Serialize};

use crate::types::message::{Message, MessageRequest};
use crate::types::shared::{ApiError, ErrorBody, Metadata};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct MessageBatchCreateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
    #[serde(default)]
    pub requests: Vec<MessageBatchRequestItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageBatchRequestItem {
    pub custom_id: String,
    pub params: MessageRequest,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageBatch {
    pub id: String,
    #[serde(rename = "type")]
    pub object: String,
    pub processing_status: BatchProcessingStatus,
    pub request_counts: BatchRequestCounts,
    pub created_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cancel_initiated_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub results_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum BatchProcessingStatus {
    InProgress,
    Canceling,
    Ended,
    Expired,
    Other(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct BatchRequestCounts {
    #[serde(default)]
    pub processing: u32,
    #[serde(default)]
    pub succeeded: u32,
    #[serde(default)]
    pub errored: u32,
    #[serde(default)]
    pub canceled: u32,
    #[serde(default)]
    pub expired: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct MessageBatchResultList {
    #[serde(default)]
    pub data: Vec<MessageBatchResultItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_more: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageBatchResultItem {
    pub custom_id: String,
    pub result: MessageBatchResult,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum MessageBatchResult {
    Succeeded {
        message: Box<Message>,
    },
    Errored {
        #[serde(deserialize_with = "deserialize_batch_error")]
        error: ApiError,
    },
    Canceled,
    Expired,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum BatchErrorCompat {
    Envelope(ErrorBody),
    Direct(ApiError),
}

fn deserialize_batch_error<'de, D>(deserializer: D) -> Result<ApiError, D::Error>
where
    D: Deserializer<'de>,
{
    match BatchErrorCompat::deserialize(deserializer)? {
        BatchErrorCompat::Envelope(body) => Ok(body.error),
        BatchErrorCompat::Direct(error) => Ok(error),
    }
}

/// Response returned when a message batch is deleted.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeletedMessageBatch {
    pub id: String,
    #[serde(rename = "type")]
    pub object_type: String,
}
