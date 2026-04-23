use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde::Serialize;

use super::{beta_options, merge_options, MESSAGE_BATCHES_BETA_HEADER};
use crate::client::{ClientError, ClientInner, RequestOptions, Result};
use crate::pagination::page::{ListParams, PageError};
use crate::pagination::{Page, PageFetcher, PageItemStream};

const MESSAGE_BATCHES_LIST_PATH: &str = "v1/messages/batches";

#[derive(Debug, Deserialize)]
struct MessageBatchListResponse<T> {
    data: Vec<T>,
    has_more: Option<bool>,
    first_id: Option<String>,
    last_id: Option<String>,
}

fn list_options(params: &ListParams, betas: &[impl AsRef<str>]) -> Result<RequestOptions> {
    let options = beta_options(betas, Some(MESSAGE_BATCHES_BETA_HEADER))?;
    Ok(params
        .query_pairs()
        .into_iter()
        .fold(options, |options, (key, value)| {
            options.with_query(key, value)
        }))
}

fn message_batch_list_fetcher<T>(
    client: Arc<ClientInner>,
    seed_params: ListParams,
    betas: Vec<String>,
) -> PageFetcher<T, String>
where
    T: DeserializeOwned + Send + 'static,
{
    Arc::new(move |cursor: String| {
        let client = Arc::clone(&client);
        let seed_params = seed_params.clone();
        let betas = betas.clone();
        Box::pin(async move {
            let next_params = seed_params.with_next_cursor(cursor);
            let response: MessageBatchListResponse<T> = client
                .request_json(
                    reqwest::Method::GET,
                    MESSAGE_BATCHES_LIST_PATH,
                    None,
                    list_options(&next_params, &betas)
                        .map_err(|err| PageError::Callback(err.to_string()))?,
                    Some("application/json"),
                )
                .await
                .map_err(|err| PageError::Callback(err.to_string()))?;

            Ok(Some(build_message_batch_page(
                client,
                next_params,
                betas,
                response,
            )))
        })
    })
}

fn build_message_batch_page<T>(
    client: Arc<ClientInner>,
    params: ListParams,
    betas: Vec<String>,
    response: MessageBatchListResponse<T>,
) -> Page<T, String>
where
    T: DeserializeOwned + Send + 'static,
{
    let next = params.next_cursor(response.first_id.as_deref(), response.last_id.as_deref());
    Page::new(response.data)
        .with_cursor(response.has_more.unwrap_or(true), next)
        .with_ids(response.first_id, response.last_id)
        .with_fetcher(message_batch_list_fetcher(client, params, betas))
}

#[derive(Clone)]
pub struct BetaMessageBatchService {
    client: Arc<ClientInner>,
}

impl BetaMessageBatchService {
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
        let options = merge_options(
            beta_options(betas, Some(MESSAGE_BATCHES_BETA_HEADER))?,
            extra_options,
        );
        self.client
            .request_json(
                reqwest::Method::POST,
                MESSAGE_BATCHES_LIST_PATH,
                Some(body),
                options,
                Some("application/json"),
            )
            .await
    }

    pub async fn get<T>(
        &self,
        message_batch_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.get_with_options(message_batch_id, betas, RequestOptions::new())
            .await
    }

    pub async fn get_with_options<T>(
        &self,
        message_batch_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let path = format!("v1/messages/batches/{}", message_batch_id.as_ref());
        let options = merge_options(
            beta_options(betas, Some(MESSAGE_BATCHES_BETA_HEADER))?,
            extra_options,
        );
        self.client
            .request_json(
                reqwest::Method::GET,
                &path,
                None,
                options,
                Some("application/json"),
            )
            .await
    }

    pub async fn list<T>(&self, betas: &[impl AsRef<str>]) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.list_with_params(&ListParams::new(), betas).await
    }

    pub async fn list_with_options<T>(
        &self,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.list_with_params_and_options(&ListParams::new(), betas, extra_options)
            .await
    }

    pub async fn list_with_params<T>(
        &self,
        params: &ListParams,
        betas: &[impl AsRef<str>],
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.list_with_params_and_options(params, betas, RequestOptions::new())
            .await
    }

    pub async fn list_with_params_and_options<T>(
        &self,
        params: &ListParams,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let options = merge_options(list_options(params, betas)?, extra_options);
        self.client
            .request_json(
                reqwest::Method::GET,
                MESSAGE_BATCHES_LIST_PATH,
                None,
                options,
                Some("application/json"),
            )
            .await
    }

    pub async fn list_page<T>(
        &self,
        params: &ListParams,
        betas: &[impl AsRef<str>],
    ) -> Result<Page<T, String>>
    where
        T: DeserializeOwned + Send + 'static,
    {
        let normalized_betas = betas
            .iter()
            .map(|beta| beta.as_ref().to_string())
            .collect::<Vec<_>>();
        let response: MessageBatchListResponse<T> = self.list_with_params(params, betas).await?;
        Ok(build_message_batch_page(
            Arc::clone(&self.client),
            params.clone(),
            normalized_betas,
            response,
        ))
    }

    pub async fn list_paginated<T>(
        &self,
        params: &ListParams,
        betas: &[impl AsRef<str>],
    ) -> Result<Page<T, String>>
    where
        T: DeserializeOwned + Send + 'static,
    {
        self.list_page(params, betas).await
    }

    pub async fn list_auto_paging<T>(
        &self,
        params: &ListParams,
        betas: &[impl AsRef<str>],
    ) -> Result<PageItemStream<T, String>>
    where
        T: DeserializeOwned + Send + 'static + Unpin,
    {
        Ok(self.list_page(params, betas).await?.into_stream())
    }

    pub async fn delete<T>(
        &self,
        message_batch_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.delete_with_options(message_batch_id, betas, RequestOptions::new())
            .await
    }

    pub async fn delete_with_options<T>(
        &self,
        message_batch_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let path = format!("v1/messages/batches/{}", message_batch_id.as_ref());
        let options = merge_options(
            beta_options(betas, Some(MESSAGE_BATCHES_BETA_HEADER))?,
            extra_options,
        );
        self.client
            .request_json(
                reqwest::Method::DELETE,
                &path,
                None,
                options,
                Some("application/json"),
            )
            .await
    }

    pub async fn cancel<T>(
        &self,
        message_batch_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.cancel_with_options(message_batch_id, betas, RequestOptions::new())
            .await
    }

    pub async fn cancel_with_options<T>(
        &self,
        message_batch_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let path = format!("v1/messages/batches/{}/cancel", message_batch_id.as_ref());
        let options = merge_options(
            beta_options(betas, Some(MESSAGE_BATCHES_BETA_HEADER))?,
            extra_options,
        );
        self.client
            .request_json(
                reqwest::Method::POST,
                &path,
                None,
                options,
                Some("application/json"),
            )
            .await
    }

    pub async fn results_streaming(
        &self,
        message_batch_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<reqwest::Response> {
        self.results_streaming_with_options(message_batch_id, betas, RequestOptions::new())
            .await
    }

    pub async fn results_streaming_with_options(
        &self,
        message_batch_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<reqwest::Response> {
        let path = format!("v1/messages/batches/{}/results", message_batch_id.as_ref());
        let mut base_options = beta_options(betas, Some(MESSAGE_BATCHES_BETA_HEADER))?;
        base_options = base_options.with_header("accept", "application/x-jsonl")?;
        let options = merge_options(base_options, extra_options);

        self.client
            .request_raw(reqwest::Method::GET, &path, None, options, None)
            .await
    }
}
