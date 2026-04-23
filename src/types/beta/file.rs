use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum BetaFilePurpose {
    Assistants,
    Vision,
    Retrieval,
    Other(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum BetaFileStatus {
    Uploaded,
    Processing,
    Ready,
    Failed,
    Deleted,
    Other(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaFile {
    pub id: String,
    #[serde(rename = "type")]
    pub object: String,
    pub created_at: String,
    pub filename: String,
    #[serde(rename = "size_bytes", alias = "bytes")]
    pub size_bytes: u64,
    #[serde(rename = "mime_type", alias = "media_type")]
    pub mime_type: String,
    #[serde(default)]
    pub downloadable: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purpose: Option<BetaFilePurpose>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<BetaFileStatus>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BetaFileUploadRequest {
    pub file: Vec<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purpose: Option<BetaFilePurpose>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_base64: Option<String>,
    #[serde(
        default,
        rename = "mime_type",
        alias = "media_type",
        skip_serializing_if = "Option::is_none"
    )]
    pub mime_type: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaFileListParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_id: Option<String>,
}

impl BetaFileListParams {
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaFileMultipartUploadRequest {
    pub file: Vec<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purpose: Option<BetaFilePurpose>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
}

impl BetaFileMultipartUploadRequest {
    pub fn new(file: impl Into<Vec<u8>>) -> Self {
        Self {
            file: file.into(),
            filename: None,
            purpose: None,
            media_type: None,
        }
    }

    pub fn with_filename(mut self, filename: impl Into<String>) -> Self {
        self.filename = Some(filename.into());
        self
    }

    pub fn with_purpose(mut self, purpose: BetaFilePurpose) -> Self {
        self.purpose = Some(purpose);
        self
    }

    pub fn with_media_type(mut self, media_type: impl Into<String>) -> Self {
        self.media_type = Some(media_type.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaFileRef {
    pub file_id: String,
}

/// Response returned when a beta file is deleted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaDeletedFile {
    /// ID of the deleted file.
    pub id: String,
    /// Deleted object type. For file deletion, this is always "file_deleted".
    #[serde(rename = "type")]
    pub object_type: String,
}
