use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use crate::client::{ClientError, ClientInner, RequestOptions, Result};
use crate::types::completion::{Completion, CompletionRequest};

#[derive(Clone)]
pub struct CompletionService {
    client: Arc<ClientInner>,
}

impl CompletionService {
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
                "v1/complete",
                Some(body),
                options,
                Some("application/json"),
            )
            .await
    }

    pub async fn create_typed(&self, params: &CompletionRequest) -> Result<Completion> {
        self.create_typed_with_options(params, RequestOptions::new())
            .await
    }

    pub async fn create_typed_with_options(
        &self,
        params: &CompletionRequest,
        options: RequestOptions,
    ) -> Result<Completion> {
        let body = serde_json::to_value(params).map_err(ClientError::Serialization)?;
        let base_options = completion_options(&params.betas)?;
        let merged = merge_completion_options(base_options, options);

        self.client
            .request_json(
                reqwest::Method::POST,
                "v1/complete",
                Some(body),
                merged,
                Some("application/json"),
            )
            .await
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
                "v1/complete",
                Some(body),
                options,
                Some("text/event-stream"),
            )
            .await
    }

    pub async fn create_streaming_typed(
        &self,
        params: &CompletionRequest,
    ) -> Result<reqwest::Response> {
        self.create_streaming_typed_with_options(params, RequestOptions::new())
            .await
    }

    pub async fn create_streaming_typed_with_options(
        &self,
        params: &CompletionRequest,
        options: RequestOptions,
    ) -> Result<reqwest::Response> {
        let mut body = serde_json::to_value(params).map_err(ClientError::Serialization)?;
        if let Value::Object(ref mut map) = body {
            map.insert("stream".to_string(), Value::Bool(true));
        }
        let base_options = completion_options(&params.betas)?;
        let merged = merge_completion_options(base_options, options);

        self.client
            .request_raw(
                reqwest::Method::POST,
                "v1/complete",
                Some(body),
                merged,
                Some("text/event-stream"),
            )
            .await
    }
}

fn completion_options(betas: &[String]) -> Result<RequestOptions> {
    let mut options = RequestOptions::new();
    for beta in betas {
        options = options.with_beta_header(beta)?;
    }
    Ok(options)
}

fn merge_completion_options(mut base: RequestOptions, extra: RequestOptions) -> RequestOptions {
    base.headers.extend(extra.headers);
    base.query.extend(extra.query);
    base.removed_headers.extend(extra.removed_headers);
    base.removed_query.extend(extra.removed_query);
    if extra.timeout.is_some() {
        base.timeout = extra.timeout;
    }
    base
}
