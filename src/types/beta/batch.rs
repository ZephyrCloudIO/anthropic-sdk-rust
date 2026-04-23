use serde::Deserialize;
use serde::{Deserializer, Serialize};

use crate::types::message::{Message, MessageRequest};
use crate::types::shared::{ApiError, ErrorBody, Metadata};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BetaMessageBatchCreateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
    #[serde(default)]
    pub requests: Vec<BetaMessageBatchRequestItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaMessageBatchRequestItem {
    pub custom_id: String,
    pub params: MessageRequest,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaMessageBatch {
    pub id: String,
    #[serde(rename = "type")]
    pub object: String,
    pub processing_status: BetaBatchProcessingStatus,
    pub request_counts: BetaBatchRequestCounts,
    pub created_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cancel_initiated_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub results_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum BetaBatchProcessingStatus {
    InProgress,
    Canceling,
    Ended,
    Expired,
    Other(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct BetaBatchRequestCounts {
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
pub struct BetaMessageBatchResultList {
    #[serde(default)]
    pub data: Vec<BetaMessageBatchResultItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_more: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaMessageBatchResultItem {
    pub custom_id: String,
    pub result: BetaMessageBatchResult,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum BetaMessageBatchResult {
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

/// Response returned when a beta message batch is deleted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaDeletedMessageBatch {
    /// ID of the Message Batch.
    pub id: String,
    /// Deleted object type. For Message Batches, this is always "message_batch_deleted".
    #[serde(rename = "type")]
    pub object_type: String,
}
