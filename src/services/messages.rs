use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use crate::client::{ClientError, ClientInner, RequestOptions, Result};
use crate::types::message::{
    Message, MessageCountTokensRequest, MessageRequest, MessageTokensCount,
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
        let body = serde_json::to_value(params).map_err(ClientError::Serialization)?;
        self.client
            .request_json(
                reqwest::Method::POST,
                "v1/messages",
                Some(body),
                RequestOptions::new(),
                Some("application/json"),
            )
            .await
    }

    pub async fn create_typed(&self, params: &MessageRequest) -> Result<Message> {
        self.create(params).await
    }

    pub async fn create_streaming<B>(&self, params: &B) -> Result<reqwest::Response>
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
                RequestOptions::new(),
                Some("text/event-stream"),
            )
            .await
    }

    pub async fn create_streaming_typed(
        &self,
        params: &MessageRequest,
    ) -> Result<reqwest::Response> {
        self.create_streaming(params).await
    }

    pub async fn count_tokens<B, T>(&self, params: &B) -> Result<T>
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
                RequestOptions::new(),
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
}
