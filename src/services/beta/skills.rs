use std::sync::Arc;

use reqwest::header::{HeaderMap, HeaderValue};
use reqwest::Url;
use serde::de::DeserializeOwned;

use super::{beta_options, merge_options, BetaSkillVersionService, SKILLS_BETA_HEADER};
use crate::client::{api_error_from_parts, ClientError, ClientInner, RequestOptions, Result};
use crate::pagination::page::PageError;
use crate::pagination::{Page, PageFetcher, PageItemStream};
use crate::types::beta::{BetaSkillCreateParams, BetaSkillListParams, BetaSkillListResponse};

const SKILLS_LIST_PATH: &str = "v1/skills";
const ANTHROPIC_VERSION: &str = "2023-06-01";

fn owned_betas(betas: &[impl AsRef<str>]) -> Vec<String> {
    betas.iter().map(|beta| beta.as_ref().to_string()).collect()
}

fn list_options(params: &BetaSkillListParams, betas: &[String]) -> Result<RequestOptions> {
    let options = beta_options(betas, Some(SKILLS_BETA_HEADER))?;
    Ok(params
        .query_pairs()
        .into_iter()
        .fold(options, |options, (key, value)| {
            options.with_query(key, value)
        }))
}

fn skill_list_fetcher<T>(
    client: Arc<ClientInner>,
    seed_params: BetaSkillListParams,
    betas: Vec<String>,
) -> PageFetcher<T, String>
where
    T: DeserializeOwned + Send + 'static,
{
    Arc::new(move |next_page: String| {
        let client = Arc::clone(&client);
        let seed_params = seed_params.clone();
        let betas = betas.clone();
        Box::pin(async move {
            let next_params = seed_params.with_page(next_page);
            let options = list_options(&next_params, &betas)
                .map_err(|err| PageError::Callback(err.to_string()))?;
            let response: BetaSkillListResponse<T> = client
                .request_json(
                    reqwest::Method::GET,
                    SKILLS_LIST_PATH,
                    None,
                    options,
                    Some("application/json"),
                )
                .await
                .map_err(|err| PageError::Callback(err.to_string()))?;

            Ok(Some(build_skill_page(client, next_params, betas, response)))
        })
    })
}

fn build_skill_page<T>(
    client: Arc<ClientInner>,
    params: BetaSkillListParams,
    betas: Vec<String>,
    response: BetaSkillListResponse<T>,
) -> Page<T, String>
where
    T: DeserializeOwned + Send + 'static,
{
    let has_more = response
        .has_more
        .unwrap_or_else(|| response.next_page.is_some());
    Page::new(response.data)
        .with_cursor(has_more, response.next_page)
        .with_fetcher(skill_list_fetcher(client, params, betas))
}

fn resolve_url(client: &ClientInner, path: &str) -> Result<Url> {
    let base = Url::parse(&client.config.base_url).map_err(ClientError::Url)?;
    let trimmed = path.trim_start_matches('/');
    base.join(trimmed).map_err(ClientError::Url)
}

fn apply_auth_headers(client: &ClientInner, headers: &mut HeaderMap) -> Result<()> {
    if let Some(api_key) = &client.config.api_key {
        headers.insert("x-api-key", HeaderValue::from_str(api_key)?);
    }

    if let Some(auth_token) = &client.config.auth_token {
        let bearer = format!("Bearer {auth_token}");
        headers.insert("authorization", HeaderValue::from_str(&bearer)?);
    }

    Ok(())
}

pub(super) async fn request_multipart_json<T>(
    client: &ClientInner,
    method: reqwest::Method,
    path: &str,
    form: reqwest::multipart::Form,
    options: RequestOptions,
) -> Result<T>
where
    T: DeserializeOwned,
{
    let url = resolve_url(client, path)?;

    let mut headers = client.config.default_headers.clone();
    headers.extend(options.headers);
    apply_auth_headers(client, &mut headers)?;
    headers.insert(
        "anthropic-version",
        HeaderValue::from_static(ANTHROPIC_VERSION),
    );
    headers.insert("accept", HeaderValue::from_static("application/json"));

    if client.config.timeout != std::time::Duration::ZERO {
        let timeout_secs = client.config.timeout.as_secs().to_string();
        headers.insert("x-stainless-timeout", HeaderValue::from_str(&timeout_secs)?);
    }

    let response = client
        .config
        .http_client
        .request(method, url)
        .timeout(client.config.timeout)
        .query(&client.config.default_query)
        .query(&options.query)
        .headers(headers)
        .multipart(form)
        .send()
        .await
        .map_err(ClientError::Transport)?;

    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.bytes().await.map_err(ClientError::Transport)?;

    if !status.is_success() {
        return Err(api_error_from_parts(status, &headers, &bytes));
    }

    serde_json::from_slice(&bytes).map_err(ClientError::Serialization)
}

#[derive(Clone)]
pub struct BetaSkillService {
    client: Arc<ClientInner>,
    pub versions: BetaSkillVersionService,
}

impl BetaSkillService {
    pub(crate) fn new(client: Arc<ClientInner>) -> Self {
        Self {
            versions: BetaSkillVersionService::new(client.clone()),
            client,
        }
    }

    pub async fn create<T>(
        &self,
        params: &BetaSkillCreateParams,
        betas: &[impl AsRef<str>],
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.create_with_options(params, betas, RequestOptions::new())
            .await
    }

    pub async fn create_with_options<T>(
        &self,
        params: &BetaSkillCreateParams,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let mut form = reqwest::multipart::Form::new();

        if let Some(display_title) = params.display_title.as_deref() {
            form = form.text("display_title", display_title.to_string());
        }

        for file in &params.files {
            let part =
                reqwest::multipart::Part::bytes(file.data.clone()).file_name(file.filename.clone());
            let part = if let Some(content_type) = file.content_type.as_deref() {
                part.mime_str(content_type)
                    .map_err(ClientError::BuildRequest)?
            } else {
                part
            };
            form = form.part("files", part);
        }

        let options = merge_options(
            beta_options(betas, Some(SKILLS_BETA_HEADER))?,
            extra_options,
        );
        request_multipart_json(
            &self.client,
            reqwest::Method::POST,
            SKILLS_LIST_PATH,
            form,
            options,
        )
        .await
    }

    pub async fn get<T>(&self, skill_id: impl AsRef<str>, betas: &[impl AsRef<str>]) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.get_with_options(skill_id, betas, RequestOptions::new())
            .await
    }

    pub async fn get_with_options<T>(
        &self,
        skill_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let path = format!("v1/skills/{}", skill_id.as_ref());
        let options = merge_options(
            beta_options(betas, Some(SKILLS_BETA_HEADER))?,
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
        self.list_with_params(&BetaSkillListParams::new(), betas)
            .await
    }

    pub async fn list_with_options<T>(
        &self,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.list_with_params_and_options(&BetaSkillListParams::new(), betas, extra_options)
            .await
    }

    pub async fn list_with_params<T>(
        &self,
        params: &BetaSkillListParams,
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
        params: &BetaSkillListParams,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let owned_betas = owned_betas(betas);
        let options = merge_options(list_options(params, &owned_betas)?, extra_options);
        self.client
            .request_json(
                reqwest::Method::GET,
                SKILLS_LIST_PATH,
                None,
                options,
                Some("application/json"),
            )
            .await
    }

    pub async fn list_page<T>(
        &self,
        params: &BetaSkillListParams,
        betas: &[impl AsRef<str>],
    ) -> Result<Page<T, String>>
    where
        T: DeserializeOwned + Send + 'static,
    {
        let owned_betas = owned_betas(betas);
        let response: BetaSkillListResponse<T> = self
            .client
            .request_json(
                reqwest::Method::GET,
                SKILLS_LIST_PATH,
                None,
                list_options(params, &owned_betas)?,
                Some("application/json"),
            )
            .await?;

        Ok(build_skill_page(
            Arc::clone(&self.client),
            params.clone(),
            owned_betas,
            response,
        ))
    }

    pub async fn list_paginated<T>(
        &self,
        params: &BetaSkillListParams,
        betas: &[impl AsRef<str>],
    ) -> Result<Page<T, String>>
    where
        T: DeserializeOwned + Send + 'static,
    {
        self.list_page(params, betas).await
    }

    pub async fn list_auto_paging<T>(
        &self,
        params: &BetaSkillListParams,
        betas: &[impl AsRef<str>],
    ) -> Result<PageItemStream<T, String>>
    where
        T: DeserializeOwned + Send + 'static + Unpin,
    {
        Ok(self.list_page(params, betas).await?.into_stream())
    }

    pub async fn delete<T>(&self, skill_id: impl AsRef<str>, betas: &[impl AsRef<str>]) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.delete_with_options(skill_id, betas, RequestOptions::new())
            .await
    }

    pub async fn delete_with_options<T>(
        &self,
        skill_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let path = format!("v1/skills/{}", skill_id.as_ref());
        let options = merge_options(
            beta_options(betas, Some(SKILLS_BETA_HEADER))?,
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
}
