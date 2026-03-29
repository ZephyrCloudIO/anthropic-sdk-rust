use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use super::beta_options;
use crate::client::{ClientError, ClientInner, Result};
use crate::types::beta::{
    BetaMessageCountTokensRequest, BetaMessageRequest, BetaMessageResponse, BetaMessageTokensCount,
};

#[derive(Clone)]
pub struct BetaMessageService {
    client: Arc<ClientInner>,
}

impl BetaMessageService {
    pub(crate) fn new(client: Arc<ClientInner>) -> Self {
        Self { client }
    }

    pub async fn create<B, T>(&self, params: &B, betas: &[impl AsRef<str>]) -> Result<T>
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
                beta_options(betas, None)?,
                Some("application/json"),
            )
            .await
    }

    pub async fn create_typed(
        &self,
        params: &BetaMessageRequest,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaMessageResponse> {
        self.create(params, betas).await
    }

    pub async fn create_streaming<B>(
        &self,
        params: &B,
        betas: &[impl AsRef<str>],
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
                beta_options(betas, None)?,
                Some("text/event-stream"),
            )
            .await
    }

    pub async fn create_streaming_typed(
        &self,
        params: &BetaMessageRequest,
        betas: &[impl AsRef<str>],
    ) -> Result<reqwest::Response> {
        self.create_streaming(params, betas).await
    }

    pub async fn count_tokens<B, T>(&self, params: &B, betas: &[impl AsRef<str>]) -> Result<T>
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
                beta_options(betas, None)?,
                Some("application/json"),
            )
            .await
    }

    pub async fn count_tokens_typed(
        &self,
        params: &BetaMessageCountTokensRequest,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaMessageTokensCount> {
        self.count_tokens(params, betas).await
    }
}
