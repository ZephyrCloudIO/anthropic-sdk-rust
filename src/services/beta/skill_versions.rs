use std::sync::Arc;

use serde::de::DeserializeOwned;

use super::skills::request_multipart_json;
use super::{beta_options, merge_options, SKILLS_BETA_HEADER};
use crate::client::{ClientError, ClientInner, RequestOptions, Result};
use crate::pagination::page::PageError;
use crate::pagination::{Page, PageFetcher, PageItemStream};
use crate::types::beta::{
    BetaSkillVersionCreateParams, BetaSkillVersionListParams, BetaSkillVersionListResponse,
};

fn owned_betas(betas: &[impl AsRef<str>]) -> Vec<String> {
    betas.iter().map(|beta| beta.as_ref().to_string()).collect()
}

fn list_options(params: &BetaSkillVersionListParams, betas: &[String]) -> Result<RequestOptions> {
    let options = beta_options(betas, Some(SKILLS_BETA_HEADER))?;
    Ok(params
        .query_pairs()
        .into_iter()
        .fold(options, |options, (key, value)| {
            options.with_query(key, value)
        }))
}

fn skill_version_list_fetcher<T>(
    client: Arc<ClientInner>,
    skill_id: String,
    seed_params: BetaSkillVersionListParams,
    betas: Vec<String>,
) -> PageFetcher<T, String>
where
    T: DeserializeOwned + Send + 'static,
{
    Arc::new(move |next_page: String| {
        let client = Arc::clone(&client);
        let skill_id = skill_id.clone();
        let seed_params = seed_params.clone();
        let betas = betas.clone();
        Box::pin(async move {
            let next_params = seed_params.with_page(next_page);
            let options = list_options(&next_params, &betas)
                .map_err(|err| PageError::Callback(err.to_string()))?;
            let path = format!("v1/skills/{}/versions", skill_id);
            let response: BetaSkillVersionListResponse<T> = client
                .request_json(
                    reqwest::Method::GET,
                    &path,
                    None,
                    options,
                    Some("application/json"),
                )
                .await
                .map_err(|err| PageError::Callback(err.to_string()))?;

            Ok(Some(build_skill_version_page(
                client,
                skill_id,
                next_params,
                betas,
                response,
            )))
        })
    })
}

fn build_skill_version_page<T>(
    client: Arc<ClientInner>,
    skill_id: String,
    params: BetaSkillVersionListParams,
    betas: Vec<String>,
    response: BetaSkillVersionListResponse<T>,
) -> Page<T, String>
where
    T: DeserializeOwned + Send + 'static,
{
    let has_more = response
        .has_more
        .unwrap_or_else(|| response.next_page.is_some());
    Page::new(response.data)
        .with_cursor(has_more, response.next_page)
        .with_fetcher(skill_version_list_fetcher(client, skill_id, params, betas))
}

#[derive(Clone)]
pub struct BetaSkillVersionService {
    client: Arc<ClientInner>,
}

impl BetaSkillVersionService {
    pub(crate) fn new(client: Arc<ClientInner>) -> Self {
        Self { client }
    }

    pub async fn create<T>(
        &self,
        skill_id: impl AsRef<str>,
        params: &BetaSkillVersionCreateParams,
        betas: &[impl AsRef<str>],
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.create_with_options(skill_id, params, betas, RequestOptions::new())
            .await
    }

    pub async fn create_with_options<T>(
        &self,
        skill_id: impl AsRef<str>,
        params: &BetaSkillVersionCreateParams,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let mut form = reqwest::multipart::Form::new();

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

        let path = format!("v1/skills/{}/versions", skill_id.as_ref());
        let options = merge_options(
            beta_options(betas, Some(SKILLS_BETA_HEADER))?,
            extra_options,
        );
        request_multipart_json(&self.client, reqwest::Method::POST, &path, form, options).await
    }

    pub async fn get<T>(
        &self,
        skill_id: impl AsRef<str>,
        version: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.get_with_options(skill_id, version, betas, RequestOptions::new())
            .await
    }

    pub async fn get_with_options<T>(
        &self,
        skill_id: impl AsRef<str>,
        version: impl AsRef<str>,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let path = format!(
            "v1/skills/{}/versions/{}",
            skill_id.as_ref(),
            version.as_ref()
        );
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

    pub async fn list<T>(&self, skill_id: impl AsRef<str>, betas: &[impl AsRef<str>]) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.list_with_params(skill_id, &BetaSkillVersionListParams::new(), betas)
            .await
    }

    pub async fn list_with_options<T>(
        &self,
        skill_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.list_with_params_and_options(
            skill_id,
            &BetaSkillVersionListParams::new(),
            betas,
            extra_options,
        )
        .await
    }

    pub async fn list_with_params<T>(
        &self,
        skill_id: impl AsRef<str>,
        params: &BetaSkillVersionListParams,
        betas: &[impl AsRef<str>],
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.list_with_params_and_options(skill_id, params, betas, RequestOptions::new())
            .await
    }

    pub async fn list_with_params_and_options<T>(
        &self,
        skill_id: impl AsRef<str>,
        params: &BetaSkillVersionListParams,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let path = format!("v1/skills/{}/versions", skill_id.as_ref());
        let owned_betas = owned_betas(betas);
        let options = merge_options(list_options(params, &owned_betas)?, extra_options);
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

    pub async fn list_page<T>(
        &self,
        skill_id: impl AsRef<str>,
        params: &BetaSkillVersionListParams,
        betas: &[impl AsRef<str>],
    ) -> Result<Page<T, String>>
    where
        T: DeserializeOwned + Send + 'static,
    {
        let skill_id = skill_id.as_ref().to_string();
        let path = format!("v1/skills/{}/versions", skill_id);
        let owned_betas = owned_betas(betas);
        let response: BetaSkillVersionListResponse<T> = self
            .client
            .request_json(
                reqwest::Method::GET,
                &path,
                None,
                list_options(params, &owned_betas)?,
                Some("application/json"),
            )
            .await?;

        Ok(build_skill_version_page(
            Arc::clone(&self.client),
            skill_id,
            params.clone(),
            owned_betas,
            response,
        ))
    }

    pub async fn list_paginated<T>(
        &self,
        skill_id: impl AsRef<str>,
        params: &BetaSkillVersionListParams,
        betas: &[impl AsRef<str>],
    ) -> Result<Page<T, String>>
    where
        T: DeserializeOwned + Send + 'static,
    {
        self.list_page(skill_id, params, betas).await
    }

    pub async fn list_auto_paging<T>(
        &self,
        skill_id: impl AsRef<str>,
        params: &BetaSkillVersionListParams,
        betas: &[impl AsRef<str>],
    ) -> Result<PageItemStream<T, String>>
    where
        T: DeserializeOwned + Send + 'static + Unpin,
    {
        Ok(self.list_page(skill_id, params, betas).await?.into_stream())
    }

    pub async fn delete<T>(
        &self,
        skill_id: impl AsRef<str>,
        version: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.delete_with_options(skill_id, version, betas, RequestOptions::new())
            .await
    }

    pub async fn delete_with_options<T>(
        &self,
        skill_id: impl AsRef<str>,
        version: impl AsRef<str>,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let path = format!(
            "v1/skills/{}/versions/{}",
            skill_id.as_ref(),
            version.as_ref()
        );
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
