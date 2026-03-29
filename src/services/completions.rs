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
        let body = serde_json::to_value(params).map_err(ClientError::Serialization)?;
        self.client
            .request_json(
                reqwest::Method::POST,
                "v1/complete",
                Some(body),
                RequestOptions::new(),
                Some("application/json"),
            )
            .await
    }

    pub async fn create_typed(&self, params: &CompletionRequest) -> Result<Completion> {
        let body = serde_json::to_value(params).map_err(ClientError::Serialization)?;
        let options = completion_options(&params.betas)?;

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
                "v1/complete",
                Some(body),
                RequestOptions::new(),
                Some("text/event-stream"),
            )
            .await
    }

    pub async fn create_streaming_typed(
        &self,
        params: &CompletionRequest,
    ) -> Result<reqwest::Response> {
        let mut body = serde_json::to_value(params).map_err(ClientError::Serialization)?;
        if let Value::Object(ref mut map) = body {
            map.insert("stream".to_string(), Value::Bool(true));
        }
        let options = completion_options(&params.betas)?;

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
}

fn completion_options(betas: &[String]) -> Result<RequestOptions> {
    let mut options = RequestOptions::new();
    for beta in betas {
        options = options.with_beta_header(beta)?;
    }
    Ok(options)
}
