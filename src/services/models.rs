use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde::Deserialize;

use crate::client::{ClientInner, RequestOptions, Result};
use crate::pagination::page::{ListParams, PageError};
use crate::pagination::{Page, PageFetcher, PageItemStream};

const MODELS_LIST_PATH: &str = "v1/models";

#[derive(Debug, Deserialize)]
struct ModelListResponse<T> {
    data: Vec<T>,
    has_more: Option<bool>,
    first_id: Option<String>,
    last_id: Option<String>,
}

fn list_options(params: &ListParams) -> RequestOptions {
    params
        .query_pairs()
        .into_iter()
        .fold(RequestOptions::new(), |options, (key, value)| {
            options.with_query(key, value)
        })
}

fn model_list_fetcher<T>(
    client: Arc<ClientInner>,
    seed_params: ListParams,
) -> PageFetcher<T, String>
where
    T: DeserializeOwned + Send + 'static,
{
    Arc::new(move |cursor: String| {
        let client = Arc::clone(&client);
        let seed_params = seed_params.clone();
        Box::pin(async move {
            let next_params = seed_params.with_next_cursor(cursor);
            let response: ModelListResponse<T> = client
                .request_json(
                    reqwest::Method::GET,
                    MODELS_LIST_PATH,
                    None,
                    list_options(&next_params),
                    Some("application/json"),
                )
                .await
                .map_err(|err| PageError::Callback(err.to_string()))?;

            Ok(Some(build_model_page(client, next_params, response)))
        })
    })
}

fn build_model_page<T>(
    client: Arc<ClientInner>,
    params: ListParams,
    response: ModelListResponse<T>,
) -> Page<T, String>
where
    T: DeserializeOwned + Send + 'static,
{
    let next = params.next_cursor(response.first_id.as_deref(), response.last_id.as_deref());
    Page::new(response.data)
        .with_cursor(response.has_more.unwrap_or(true), next)
        .with_ids(response.first_id, response.last_id)
        .with_fetcher(model_list_fetcher(client, params))
}

#[derive(Clone)]
pub struct ModelService {
    client: Arc<ClientInner>,
}

impl ModelService {
    pub(crate) fn new(client: Arc<ClientInner>) -> Self {
        Self { client }
    }

    pub async fn get<T>(&self, model_id: impl AsRef<str>) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.get_with_options(model_id, RequestOptions::new()).await
    }

    pub async fn get_with_options<T>(
        &self,
        model_id: impl AsRef<str>,
        options: RequestOptions,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let path = format!("v1/models/{}", model_id.as_ref());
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

    pub async fn list<T>(&self) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.list_with_params(&ListParams::new()).await
    }

    pub async fn list_with_options<T>(&self, options: RequestOptions) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.list_with_params_and_options(&ListParams::new(), options)
            .await
    }

    pub async fn list_with_params<T>(&self, params: &ListParams) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.list_with_params_and_options(params, RequestOptions::new())
            .await
    }

    pub async fn list_with_params_and_options<T>(
        &self,
        params: &ListParams,
        extra_options: RequestOptions,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let mut options = list_options(params);
        options.headers.extend(extra_options.headers);
        options.query.extend(extra_options.query);
        options
            .removed_headers
            .extend(extra_options.removed_headers);
        options.removed_query.extend(extra_options.removed_query);
        if extra_options.timeout.is_some() {
            options.timeout = extra_options.timeout;
        }
        self.client
            .request_json(
                reqwest::Method::GET,
                MODELS_LIST_PATH,
                None,
                options,
                Some("application/json"),
            )
            .await
    }

    pub async fn list_page<T>(&self, params: &ListParams) -> Result<Page<T, String>>
    where
        T: DeserializeOwned + Send + 'static,
    {
        let response: ModelListResponse<T> = self.list_with_params(params).await?;
        Ok(build_model_page(
            Arc::clone(&self.client),
            params.clone(),
            response,
        ))
    }

    pub async fn list_paginated<T>(&self, params: &ListParams) -> Result<Page<T, String>>
    where
        T: DeserializeOwned + Send + 'static,
    {
        self.list_page(params).await
    }

    pub async fn list_auto_paging<T>(
        &self,
        params: &ListParams,
    ) -> Result<PageItemStream<T, String>>
    where
        T: DeserializeOwned + Send + 'static + Unpin,
    {
        Ok(self.list_page(params).await?.into_stream())
    }
}
