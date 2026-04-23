use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde::Deserialize;

use super::{beta_options, merge_options};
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

fn list_options(params: &ListParams, betas: &[impl AsRef<str>]) -> Result<RequestOptions> {
    let options = beta_options(betas, None)?;
    Ok(params
        .query_pairs()
        .into_iter()
        .fold(options, |options, (key, value)| {
            options.with_query(key, value)
        }))
}

fn model_list_fetcher<T>(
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
            let response: ModelListResponse<T> = client
                .request_json(
                    reqwest::Method::GET,
                    MODELS_LIST_PATH,
                    None,
                    list_options(&next_params, &betas)
                        .map_err(|err| PageError::Callback(err.to_string()))?,
                    Some("application/json"),
                )
                .await
                .map_err(|err| PageError::Callback(err.to_string()))?;

            Ok(Some(build_model_page(client, next_params, betas, response)))
        })
    })
}

fn build_model_page<T>(
    client: Arc<ClientInner>,
    params: ListParams,
    betas: Vec<String>,
    response: ModelListResponse<T>,
) -> Page<T, String>
where
    T: DeserializeOwned + Send + 'static,
{
    let next = params.next_cursor(response.first_id.as_deref(), response.last_id.as_deref());
    Page::new(response.data)
        .with_cursor(response.has_more.unwrap_or(true), next)
        .with_ids(response.first_id, response.last_id)
        .with_fetcher(model_list_fetcher(client, params, betas))
}

#[derive(Clone)]
pub struct BetaModelService {
    client: Arc<ClientInner>,
}

impl BetaModelService {
    pub(crate) fn new(client: Arc<ClientInner>) -> Self {
        Self { client }
    }

    pub async fn get<T>(&self, model_id: impl AsRef<str>, betas: &[impl AsRef<str>]) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.get_with_options(model_id, betas, RequestOptions::new())
            .await
    }

    pub async fn get_with_options<T>(
        &self,
        model_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let path = format!("v1/models/{}", model_id.as_ref());
        let options = merge_options(beta_options(betas, None)?, extra_options);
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
                MODELS_LIST_PATH,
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
        let response: ModelListResponse<T> = self.list_with_params(params, betas).await?;
        Ok(build_model_page(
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
}
