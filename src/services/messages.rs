use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use crate::client::{ClientError, ClientInner, RequestOptions, Result};
use crate::types::message::{
    Message, MessageCountTokensRequest, MessageRequest, MessageTokensCount, ThinkingConfig,
};

#[derive(Clone)]
pub struct MessageService {
    client: Arc<ClientInner>,
}

impl MessageService {
    pub(crate) fn new(client: Arc<ClientInner>) -> Self {
        Self { client }
    }

    pub async fn create<B, T>(&self, params: &B) -> Result<T>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        self.create_with_options(params, RequestOptions::new())
            .await
    }

    pub async fn create_with_options<B, T>(&self, params: &B, options: RequestOptions) -> Result<T>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        let body = serde_json::to_value(params).map_err(ClientError::Serialization)?;
        self.client
            .request_json(
                reqwest::Method::POST,
                "v1/messages",
                Some(body),
                options,
                Some("application/json"),
            )
            .await
    }

    pub async fn create_typed(&self, params: &MessageRequest) -> Result<Message> {
        warn_if_thinking_enabled(params);
        self.create(params).await
    }

    pub async fn create_typed_with_options(
        &self,
        params: &MessageRequest,
        options: RequestOptions,
    ) -> Result<Message> {
        warn_if_thinking_enabled(params);
        self.create_with_options(params, options).await
    }

    pub async fn create_streaming<B>(&self, params: &B) -> Result<reqwest::Response>
    where
        B: Serialize + ?Sized,
    {
        self.create_streaming_with_options(params, RequestOptions::new())
            .await
    }

    pub async fn create_streaming_with_options<B>(
        &self,
        params: &B,
        options: RequestOptions,
    ) -> Result<reqwest::Response>
    where
        B: Serialize + ?Sized,
    {
        let mut body = serde_json::to_value(params).map_err(ClientError::Serialization)?;
        if let Value::Object(ref mut map) = body {
            map.insert("stream".to_string(), Value::Bool(true));
        }

        self.client
            .request_raw(
                reqwest::Method::POST,
                "v1/messages",
                Some(body),
                options,
                Some("text/event-stream"),
            )
            .await
    }

    pub async fn create_streaming_typed(
        &self,
        params: &MessageRequest,
    ) -> Result<reqwest::Response> {
        warn_if_thinking_enabled(params);
        self.create_streaming(params).await
    }

    pub async fn create_streaming_typed_with_options(
        &self,
        params: &MessageRequest,
        options: RequestOptions,
    ) -> Result<reqwest::Response> {
        warn_if_thinking_enabled(params);
        self.create_streaming_with_options(params, options).await
    }

    pub async fn count_tokens<B, T>(&self, params: &B) -> Result<T>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        self.count_tokens_with_options(params, RequestOptions::new())
            .await
    }

    pub async fn count_tokens_with_options<B, T>(
        &self,
        params: &B,
        options: RequestOptions,
    ) -> Result<T>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        let body = serde_json::to_value(params).map_err(ClientError::Serialization)?;
        self.client
            .request_json(
                reqwest::Method::POST,
                "v1/messages/count_tokens",
                Some(body),
                options,
                Some("application/json"),
            )
            .await
    }

    pub async fn count_tokens_typed(
        &self,
        params: &MessageCountTokensRequest,
    ) -> Result<MessageTokensCount> {
        self.count_tokens(params).await
    }

    pub async fn count_tokens_typed_with_options(
        &self,
        params: &MessageCountTokensRequest,
        options: RequestOptions,
    ) -> Result<MessageTokensCount> {
        self.count_tokens_with_options(params, options).await
    }
}

pub(crate) fn warn_if_thinking_enabled(params: &MessageRequest) {
    if !matches!(params.thinking, Some(ThinkingConfig::Enabled { .. })) {
        return;
    }

    let model = params.model.as_str();
    if !matches!(model, "claude-opus-4-6" | "claude-mythos-preview") {
        return;
    }

    eprintln!(
        "Warning: Using Claude with {model} and 'thinking.type=enabled' is deprecated. Use 'thinking.type=adaptive' instead which results in better model performance in our testing: https://platform.claude.com/docs/en/build-with-claude/adaptive-thinking"
    );
}
