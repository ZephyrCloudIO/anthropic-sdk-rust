use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use base64::Engine as _;
use reqwest::header::{HeaderMap, HeaderValue};
use reqwest::Url;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::{beta_options, merge_options, FILES_BETA_HEADER};
use crate::client::{api_error_from_parts, ClientError, ClientInner, RequestOptions, Result};
use crate::config::RequestConfig;
use crate::pagination::page::{ListParams, PageError};
use crate::pagination::{Page, PageFetcher, PageItemStream};

const FILES_PATH: &str = "v1/files";
const ANTHROPIC_VERSION: &str = "2023-06-01";
const SDK_VERSION: &str = "1.27.1";

#[derive(Debug, Deserialize)]
struct FileListResponse<T> {
    data: Vec<T>,
    has_more: Option<bool>,
    first_id: Option<String>,
    last_id: Option<String>,
}

#[derive(Clone)]
struct MultipartUploadPayload {
    file_bytes: Vec<u8>,
    file_name: Option<String>,
    media_type: Option<String>,
    text_fields: Vec<(String, String)>,
}

impl MultipartUploadPayload {
    fn to_form(&self) -> reqwest::multipart::Form {
        let mut part = reqwest::multipart::Part::bytes(self.file_bytes.clone());

        if let Some(file_name) = &self.file_name {
            part = part.file_name(file_name.clone());
        }

        if let Some(media_type) = &self.media_type {
            match part.mime_str(media_type) {
                Ok(with_media_type) => {
                    part = with_media_type;
                }
                Err(_) => {
                    part = reqwest::multipart::Part::bytes(self.file_bytes.clone());
                    if let Some(file_name) = &self.file_name {
                        part = part.file_name(file_name.clone());
                    }
                }
            }
        }

        let mut form = reqwest::multipart::Form::new().part("file", part);
        for (key, value) in &self.text_fields {
            form = form.text(key.clone(), value.clone());
        }
        form
    }
}

fn list_options(params: &ListParams, betas: &[impl AsRef<str>]) -> Result<RequestOptions> {
    let options = beta_options(betas, Some(FILES_BETA_HEADER))?;
    Ok(params
        .query_pairs()
        .into_iter()
        .fold(options, |options, (key, value)| {
            options.with_query(key, value)
        }))
}

fn file_list_fetcher<T>(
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
            let options = list_options(&next_params, &betas)
                .map_err(|err| PageError::Callback(err.to_string()))?;
            let response: FileListResponse<T> = client
                .request_json(
                    reqwest::Method::GET,
                    FILES_PATH,
                    None,
                    options,
                    Some("application/json"),
                )
                .await
                .map_err(|err| PageError::Callback(err.to_string()))?;

            Ok(Some(build_file_page(client, next_params, response, betas)))
        })
    })
}

fn build_file_page<T>(
    client: Arc<ClientInner>,
    params: ListParams,
    response: FileListResponse<T>,
    betas: Vec<String>,
) -> Page<T, String>
where
    T: DeserializeOwned + Send + 'static,
{
    let next = params.next_cursor(response.first_id.as_deref(), response.last_id.as_deref());
    Page::new(response.data)
        .with_cursor(response.has_more.unwrap_or(true), next)
        .with_ids(response.first_id, response.last_id)
        .with_fetcher(file_list_fetcher(client, params, betas))
}

#[derive(Clone)]
pub struct BetaFileService {
    client: Arc<ClientInner>,
}

impl BetaFileService {
    pub(crate) fn new(client: Arc<ClientInner>) -> Self {
        Self { client }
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
                FILES_PATH,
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
        let response: FileListResponse<T> = self.list_with_params(params, betas).await?;
        let beta_strings = betas
            .iter()
            .map(|beta| beta.as_ref().to_string())
            .collect::<Vec<_>>();

        Ok(build_file_page(
            Arc::clone(&self.client),
            params.clone(),
            response,
            beta_strings,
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

    pub async fn delete<T>(&self, file_id: impl AsRef<str>, betas: &[impl AsRef<str>]) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.delete_with_options(file_id, betas, RequestOptions::new())
            .await
    }

    pub async fn delete_with_options<T>(
        &self,
        file_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let path = format!("v1/files/{}", file_id.as_ref());
        let options = merge_options(beta_options(betas, Some(FILES_BETA_HEADER))?, extra_options);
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

    pub async fn download(
        &self,
        file_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<reqwest::Response> {
        self.download_with_options(file_id, betas, RequestOptions::new())
            .await
    }

    pub async fn download_with_options(
        &self,
        file_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<reqwest::Response> {
        let path = format!("v1/files/{}/content", file_id.as_ref());
        let options = merge_options(beta_options(betas, Some(FILES_BETA_HEADER))?, extra_options);
        self.client
            .request_raw(
                reqwest::Method::GET,
                &path,
                None,
                options,
                Some("application/binary"),
            )
            .await
    }

    pub async fn get_metadata<T>(
        &self,
        file_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.get_metadata_with_options(file_id, betas, RequestOptions::new())
            .await
    }

    pub async fn get_metadata_with_options<T>(
        &self,
        file_id: impl AsRef<str>,
        betas: &[impl AsRef<str>],
        extra_options: RequestOptions,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let path = format!("v1/files/{}", file_id.as_ref());
        let options = merge_options(beta_options(betas, Some(FILES_BETA_HEADER))?, extra_options);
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

    pub async fn upload<B, T>(&self, params: &B, betas: &[impl AsRef<str>]) -> Result<T>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        self.upload_with_options(params, betas, RequestOptions::new())
            .await
    }

    pub async fn upload_with_options<B, T>(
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
        let options = merge_options(beta_options(betas, Some(FILES_BETA_HEADER))?, extra_options);
        if let Some(payload) = multipart_payload_from_value(&body)? {
            return self.upload_multipart(payload, options).await;
        }

        self.client
            .request_json(
                reqwest::Method::POST,
                FILES_PATH,
                Some(body),
                options,
                Some("application/json"),
            )
            .await
    }

    async fn upload_multipart<T>(
        &self,
        payload: MultipartUploadPayload,
        options: RequestOptions,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let response = self
            .request_multipart_with_retry(FILES_PATH, payload, options, Some("application/json"))
            .await?;
        let status = response.status();
        let headers = response.headers().clone();
        let bytes = response.bytes().await.map_err(ClientError::Transport)?;

        if !status.is_success() {
            return Err(api_error_from_parts(status, &headers, &bytes));
        }

        serde_json::from_slice(&bytes).map_err(ClientError::Serialization)
    }

    async fn request_multipart_with_retry(
        &self,
        path: &str,
        payload: MultipartUploadPayload,
        options: RequestOptions,
        accept: Option<&str>,
    ) -> Result<reqwest::Response> {
        let max_retries = self.client.config.max_retries;
        let mut last_error: Option<ClientError> = None;

        for attempt in 0..=max_retries {
            let request = self.build_multipart_request(
                reqwest::Method::POST,
                path,
                payload.clone(),
                options.clone(),
                accept,
                attempt,
            )?;

            let response = self
                .client
                .config
                .http_client
                .execute(request)
                .await
                .map_err(ClientError::Transport);

            match response {
                Ok(resp) => {
                    if should_retry_status(&resp) && attempt < max_retries {
                        let delay = retry_delay(&resp, attempt);
                        tokio::time::sleep(delay).await;
                        continue;
                    }
                    return Ok(resp);
                }
                Err(ClientError::Transport(err)) => {
                    if attempt < max_retries {
                        let delay = retry_delay_from_transport(attempt);
                        tokio::time::sleep(delay).await;
                        continue;
                    }
                    last_error = Some(ClientError::Transport(err));
                }
                Err(err) => {
                    last_error = Some(err);
                    break;
                }
            }
        }

        Err(last_error.unwrap_or(ClientError::MissingRequestClone))
    }

    fn build_multipart_request(
        &self,
        method: reqwest::Method,
        path: &str,
        payload: MultipartUploadPayload,
        options: RequestOptions,
        accept: Option<&str>,
        retry_count: u32,
    ) -> Result<reqwest::Request> {
        let url = resolve_url(&self.client.config.base_url, path)?;
        let mut builder = self
            .client
            .config
            .http_client
            .request(method, url)
            .timeout(self.client.config.timeout)
            .multipart(payload.to_form());

        builder = builder
            .query(&self.client.config.default_query)
            .query(&options.query);

        let mut headers = self.client.config.default_headers.clone();
        headers.extend(options.headers);
        apply_telemetry_headers(&mut headers)?;
        apply_auth_headers(&self.client.config, &mut headers)?;

        if let Some(accept) = accept {
            headers.insert("accept", HeaderValue::from_str(accept)?);
        }

        if self.client.config.timeout != Duration::ZERO {
            let timeout_secs = self.client.config.timeout.as_secs().to_string();
            headers.insert("x-stainless-timeout", HeaderValue::from_str(&timeout_secs)?);
        }

        headers.insert(
            "x-stainless-retry-count",
            HeaderValue::from_str(&retry_count.to_string())?,
        );

        builder
            .headers(headers)
            .build()
            .map_err(ClientError::BuildRequest)
    }
}

fn multipart_payload_from_value(value: &Value) -> Result<Option<MultipartUploadPayload>> {
    let Some(object) = value.as_object() else {
        return Ok(None);
    };

    let mut fields = object.clone();
    let mut file_name = fields
        .get("filename")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    let mut media_type = fields
        .get("media_type")
        .or_else(|| fields.get("mime_type"))
        .and_then(Value::as_str)
        .map(ToString::to_string);

    let mut file_bytes = None;

    if let Some(file_value) = fields.remove("file") {
        if let Some(parsed_file) = parse_file_value(&file_value)? {
            if file_name.is_none() {
                file_name = parsed_file.file_name;
            }
            if media_type.is_none() {
                media_type = parsed_file.media_type;
            }
            file_bytes = Some(parsed_file.bytes);
        }
    }

    if file_bytes.is_none() {
        if let Some(data_base64_value) = fields.remove("data_base64") {
            if let Some(encoded) = data_base64_value.as_str() {
                let decoded = BASE64_STANDARD.decode(encoded).map_err(|err| {
                    ClientError::Middleware(format!("invalid base64 file payload: {err}"))
                })?;
                file_bytes = Some(decoded);
            }
        }
    } else {
        fields.remove("data_base64");
    }

    let Some(file_bytes) = file_bytes else {
        return Ok(None);
    };

    let text_fields = fields
        .into_iter()
        .map(|(key, value)| (key, value_to_form_text(&value)))
        .collect::<Vec<_>>();

    Ok(Some(MultipartUploadPayload {
        file_bytes,
        file_name,
        media_type,
        text_fields,
    }))
}

struct ParsedFileValue {
    bytes: Vec<u8>,
    file_name: Option<String>,
    media_type: Option<String>,
}

fn parse_file_value(value: &Value) -> Result<Option<ParsedFileValue>> {
    match value {
        Value::Null => Ok(None),
        Value::String(text) => Ok(Some(ParsedFileValue {
            bytes: text.as_bytes().to_vec(),
            file_name: None,
            media_type: None,
        })),
        Value::Array(items) => Ok(Some(ParsedFileValue {
            bytes: value_to_bytes(items)?,
            file_name: None,
            media_type: None,
        })),
        Value::Object(object) => parse_file_object(object),
        _ => Ok(None),
    }
}

fn parse_file_object(object: &Map<String, Value>) -> Result<Option<ParsedFileValue>> {
    let file_name = object
        .get("filename")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    let media_type = object
        .get("media_type")
        .or_else(|| object.get("mime_type"))
        .and_then(Value::as_str)
        .map(ToString::to_string);

    let bytes = if let Some(encoded) = object.get("data_base64").and_then(Value::as_str) {
        Some(BASE64_STANDARD.decode(encoded).map_err(|err| {
            ClientError::Middleware(format!("invalid base64 file payload: {err}"))
        })?)
    } else if let Some(data_value) = object.get("data") {
        match data_value {
            Value::String(text) => Some(text.as_bytes().to_vec()),
            Value::Array(items) => Some(value_to_bytes(items)?),
            _ => None,
        }
    } else {
        None
    };

    Ok(bytes.map(|bytes| ParsedFileValue {
        bytes,
        file_name,
        media_type,
    }))
}

fn value_to_bytes(items: &[Value]) -> Result<Vec<u8>> {
    let mut bytes = Vec::with_capacity(items.len());
    for value in items {
        let Some(number) = value.as_u64() else {
            return Err(ClientError::Middleware(
                "file byte array must contain unsigned integers".to_string(),
            ));
        };
        let byte = u8::try_from(number).map_err(|_| {
            ClientError::Middleware("file byte values must be between 0 and 255".to_string())
        })?;
        bytes.push(byte);
    }
    Ok(bytes)
}

fn value_to_form_text(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::Bool(v) => {
            if *v {
                "true".to_string()
            } else {
                "false".to_string()
            }
        }
        Value::Number(v) => v.to_string(),
        Value::String(v) => v.clone(),
        Value::Array(_) | Value::Object(_) => value.to_string(),
    }
}

fn resolve_url(base_url: &str, path: &str) -> Result<Url> {
    let base = Url::parse(base_url).map_err(ClientError::Url)?;
    let trimmed = path.trim_start_matches('/');
    base.join(trimmed).map_err(ClientError::Url)
}

fn apply_auth_headers(config: &RequestConfig, headers: &mut HeaderMap) -> Result<()> {
    if let Some(api_key) = &config.api_key {
        headers.insert("x-api-key", HeaderValue::from_str(api_key)?);
    }

    if let Some(auth_token) = &config.auth_token {
        let bearer = format!("Bearer {auth_token}");
        headers.insert("authorization", HeaderValue::from_str(&bearer)?);
    }

    Ok(())
}

fn apply_telemetry_headers(headers: &mut HeaderMap) -> Result<()> {
    headers.insert(
        "anthropic-version",
        HeaderValue::from_static(ANTHROPIC_VERSION),
    );
    headers.insert("x-stainless-lang", HeaderValue::from_static("rust"));
    headers.insert(
        "x-stainless-package-version",
        HeaderValue::from_static(SDK_VERSION),
    );
    headers.insert("x-stainless-os", HeaderValue::from_str(&normalized_os())?);
    headers.insert(
        "x-stainless-arch",
        HeaderValue::from_str(&normalized_arch())?,
    );
    headers.insert("x-stainless-runtime", HeaderValue::from_static("tokio"));
    headers.insert(
        "x-stainless-runtime-version",
        HeaderValue::from_static("unknown"),
    );
    Ok(())
}

fn should_retry_status(response: &reqwest::Response) -> bool {
    if let Some(value) = response.headers().get("x-should-retry") {
        if let Ok(value) = value.to_str() {
            if value.eq_ignore_ascii_case("true") {
                return true;
            }
            if value.eq_ignore_ascii_case("false") {
                return false;
            }
        }
    }

    let status = response.status();
    status == reqwest::StatusCode::REQUEST_TIMEOUT
        || status == reqwest::StatusCode::CONFLICT
        || status == reqwest::StatusCode::TOO_MANY_REQUESTS
        || status.is_server_error()
}

fn parse_retry_after(response: &reqwest::Response) -> Option<Duration> {
    if let Some(value) = response.headers().get("retry-after-ms") {
        if let Ok(value) = value.to_str() {
            if let Ok(ms) = value.parse::<f64>() {
                if ms.is_sign_positive() {
                    return Some(Duration::from_millis(ms as u64));
                }
            }
        }
    }

    if let Some(value) = response.headers().get("retry-after") {
        if let Ok(value) = value.to_str() {
            if let Ok(seconds) = value.parse::<f64>() {
                if seconds.is_sign_positive() {
                    return Some(Duration::from_secs_f64(seconds));
                }
            }
        }
    }

    None
}

fn retry_delay(response: &reqwest::Response, retry_count: u32) -> Duration {
    if let Some(delay) = parse_retry_after(response) {
        return delay;
    }
    exponential_backoff_with_quarter_jitter(retry_count)
}

fn retry_delay_from_transport(retry_count: u32) -> Duration {
    exponential_backoff_with_quarter_jitter(retry_count)
}

fn exponential_backoff_with_quarter_jitter(retry_count: u32) -> Duration {
    let base =
        (Duration::from_millis(500) * 2u32.saturating_pow(retry_count)).min(Duration::from_secs(8));
    let quarter = base / 4;

    if quarter.is_zero() {
        return base;
    }

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .subsec_nanos() as u64;

    let jitter_ns = nanos % (quarter.as_nanos() as u64 + 1);
    let jitter = Duration::from_nanos(jitter_ns);
    base.saturating_sub(jitter)
}

fn normalized_os() -> String {
    match std::env::consts::OS {
        "ios" => "iOS".to_string(),
        "android" => "Android".to_string(),
        "macos" => "MacOS".to_string(),
        "windows" => "Windows".to_string(),
        "freebsd" => "FreeBSD".to_string(),
        "openbsd" => "OpenBSD".to_string(),
        "linux" => "Linux".to_string(),
        other => format!("Other:{other}"),
    }
}

fn normalized_arch() -> String {
    match std::env::consts::ARCH {
        "x86" | "i386" | "i586" | "i686" => "x32".to_string(),
        "x86_64" | "amd64" => "x64".to_string(),
        "arm" => "arm".to_string(),
        "aarch64" => "arm64".to_string(),
        other => format!("other:{other}"),
    }
}
