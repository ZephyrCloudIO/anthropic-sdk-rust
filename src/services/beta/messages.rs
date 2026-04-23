use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use super::{beta_options, merge_options};
use crate::client::{ClientError, ClientInner, RequestOptions, Result};
use crate::services::messages::warn_if_thinking_enabled;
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
        self.create_with_options(params, betas, RequestOptions::new())
            .await
    }

    pub async fn create_with_options<B, T>(
        &self,
        params: &B,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<T>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        let body = serde_json::to_value(params).map_err(ClientError::Serialization)?;
        let options = merge_options(beta_options(betas, None)?, extra_options);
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

    pub async fn create_typed(
        &self,
        params: &BetaMessageRequest,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaMessageResponse> {
        warn_if_thinking_enabled(&params.params);
        self.create(params, betas).await
    }

    pub async fn create_typed_with_options(
        &self,
        params: &BetaMessageRequest,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<BetaMessageResponse> {
        warn_if_thinking_enabled(&params.params);
        self.create_with_options(params, betas, extra_options).await
    }

    pub async fn create_streaming<B>(
        &self,
        params: &B,
        betas: &[impl AsRef<str>],
    ) -> Result<reqwest::Response>
    where
        B: Serialize + ?Sized,
    {
        self.create_streaming_with_options(params, betas, RequestOptions::new())
            .await
    }

    pub async fn create_streaming_with_options<B>(
        &self,
        params: &B,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<reqwest::Response>
    where
        B: Serialize + ?Sized,
    {
        let mut body = serde_json::to_value(params).map_err(ClientError::Serialization)?;
        if let Value::Object(ref mut map) = body {
            map.insert("stream".to_string(), Value::Bool(true));
        }

        let options = merge_options(beta_options(betas, None)?, extra_options);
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
        params: &BetaMessageRequest,
        betas: &[impl AsRef<str>],
    ) -> Result<reqwest::Response> {
        warn_if_thinking_enabled(&params.params);
        self.create_streaming(params, betas).await
    }

    pub async fn create_streaming_typed_with_options(
        &self,
        params: &BetaMessageRequest,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<reqwest::Response> {
        warn_if_thinking_enabled(&params.params);
        self.create_streaming_with_options(params, betas, extra_options)
            .await
    }

    pub async fn count_tokens<B, T>(&self, params: &B, betas: &[impl AsRef<str>]) -> Result<T>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        self.count_tokens_with_options(params, betas, RequestOptions::new())
            .await
    }

    pub async fn count_tokens_with_options<B, T>(
        &self,
        params: &B,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<T>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        let body = serde_json::to_value(params).map_err(ClientError::Serialization)?;
        let options = merge_options(beta_options(betas, None)?, extra_options);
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
        params: &BetaMessageCountTokensRequest,
        betas: &[impl AsRef<str>],
    ) -> Result<BetaMessageTokensCount> {
        self.count_tokens(params, betas).await
    }

    pub async fn count_tokens_typed_with_options(
        &self,
        params: &BetaMessageCountTokensRequest,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<BetaMessageTokensCount> {
        self.count_tokens_with_options(params, betas, extra_options)
            .await
    }
}
