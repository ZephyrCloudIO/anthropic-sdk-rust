use std::collections::HashMap;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::sync::Arc;

use futures::future::BoxFuture;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, CONTENT_LENGTH, CONTENT_TYPE};
use reqwest::Method;
use serde_json::{Map, Value};
use url::Url;

pub type BedrockResult<T> = Result<T, BedrockError>;

const BEDROCK_VERSION: &str = "bedrock-2023-05-31";
const BEDROCK_MESSAGES_PATH: &str = "/v1/messages";
const BEDROCK_COMPLETIONS_PATH: &str = "/v1/complete";
const BEDROCK_BETA_HEADER: &str = "anthropic-beta";

#[derive(Debug)]
pub enum BedrockError {
    MissingModel,
    InvalidBody(&'static str),
    Json(serde_json::Error),
    HeaderValue(reqwest::header::InvalidHeaderValue),
    Signer(String),
}

impl Display for BedrockError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingModel => write!(f, "bedrock request is missing a model"),
            Self::InvalidBody(msg) => write!(f, "bedrock request body is invalid: {msg}"),
            Self::Json(err) => write!(f, "bedrock request body JSON error: {err}"),
            Self::HeaderValue(err) => write!(f, "bedrock header value is invalid: {err}"),
            Self::Signer(msg) => write!(f, "bedrock signer failed: {msg}"),
        }
    }
}

impl Error for BedrockError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Json(err) => Some(err),
            Self::HeaderValue(err) => Some(err),
            Self::MissingModel | Self::InvalidBody(_) | Self::Signer(_) => None,
        }
    }
}

impl From<serde_json::Error> for BedrockError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

impl From<reqwest::header::InvalidHeaderValue> for BedrockError {
    fn from(value: reqwest::header::InvalidHeaderValue) -> Self {
        Self::HeaderValue(value)
    }
}

#[derive(Clone, Debug)]
pub struct BedrockRequest {
    pub url: String,
    pub headers: HashMap<String, String>,
    pub body: Value,
}

impl BedrockRequest {
    pub fn new(url: impl Into<String>, body: Value) -> Self {
        Self {
            url: url.into(),
            headers: HashMap::new(),
            body,
        }
    }
}

pub trait BedrockSigner: Send + Sync {
    fn sign(&self, request: &mut BedrockRequest) -> BedrockResult<()>;
}

#[derive(Clone)]
pub struct BedrockMiddleware {
    pub region: String,
    pub signer: Option<Arc<dyn BedrockSigner>>,
}

impl BedrockMiddleware {
    pub fn new(region: impl Into<String>) -> Self {
        Self {
            region: region.into(),
            signer: None,
        }
    }

    pub fn with_signer(mut self, signer: Arc<dyn BedrockSigner>) -> Self {
        self.signer = Some(signer);
        self
    }

    pub fn apply(&self, mut request: BedrockRequest) -> BedrockResult<BedrockRequest> {
        let (model, stream) = extract_model_and_stream(&request.body)?;
        request.url = rewrite_bedrock_url(&request.url, &model, stream);
        rewrite_bedrock_body(&mut request.body)?;
        move_bedrock_beta_headers_from_map(&mut request.headers, &mut request.body)?;
        request
            .headers
            .entry("content-type".to_string())
            .or_insert_with(|| "application/json".to_string());

        if let Some(signer) = &self.signer {
            signer.sign(&mut request)?;
        }

        Ok(request)
    }

    fn mutate_http_request(&self, request: &mut reqwest::Request) -> BedrockResult<()> {
        let should_rewrite = request.method() == Method::POST
            && should_rewrite_bedrock_endpoint(request.url().path());
        let mut body = read_json_body(request)?;

        if should_rewrite && body.is_none() {
            return Err(BedrockError::InvalidBody(
                "request body is required for Bedrock endpoint rewrite",
            ));
        }

        if let Some(body_value) = body.as_mut() {
            let operation = if should_rewrite {
                let (model, stream) = extract_model_and_stream(body_value)?;
                rewrite_bedrock_request_path(request.url_mut(), &model, stream)?;
                Some(())
            } else {
                None
            };
            let _ = operation;
            rewrite_bedrock_body(body_value)?;
            move_bedrock_beta_headers_from_header_map(request.headers_mut(), body_value)?;
        } else {
            request.headers_mut().remove(BEDROCK_BETA_HEADER);
        }

        if !request.headers().contains_key(CONTENT_TYPE) {
            request
                .headers_mut()
                .insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        }

        if let Some(signer) = &self.signer {
            let mut signable = BedrockRequest {
                url: request.url().to_string(),
                headers: copy_headers_for_signer(request.headers()),
                body: body.clone().unwrap_or(Value::Null),
            };
            signer.sign(&mut signable)?;
            apply_signer_headers(request.headers_mut(), &signable.headers)?;
            let signed_url = Url::parse(&signable.url)
                .map_err(|err| BedrockError::Signer(format!("invalid signed URL: {err}")))?;
            *request.url_mut() = signed_url;
            body = match signable.body {
                Value::Null => body,
                other => Some(other),
            };
        }

        if let Some(body_value) = body.as_ref() {
            write_json_body(request, body_value)?;
        }

        Ok(())
    }
}

pub fn rewrite_bedrock_url(base_url: &str, model: &str, stream: bool) -> String {
    match Url::parse(base_url) {
        Ok(mut url) => match rewrite_bedrock_request_path(&mut url, model, stream) {
            Ok(()) => url.to_string(),
            Err(_) => rewrite_bedrock_url_fallback(base_url, model, stream),
        },
        Err(_) => rewrite_bedrock_url_fallback(base_url, model, stream),
    }
}

pub fn rewrite_bedrock_body(body: &mut Value) -> BedrockResult<()> {
    let map = body_as_object_mut(body)?;
    let _ = map.remove("model");
    let _ = map.remove("stream");
    map.entry("anthropic_version".to_string())
        .or_insert_with(|| Value::String(BEDROCK_VERSION.to_string()));
    Ok(())
}

pub fn extract_model_and_stream(body: &Value) -> BedrockResult<(String, bool)> {
    let map = body
        .as_object()
        .ok_or(BedrockError::InvalidBody("body must be an object"))?;

    let model = map
        .get("model")
        .and_then(Value::as_str)
        .ok_or(BedrockError::MissingModel)?
        .to_string();

    let stream = map.get("stream").and_then(Value::as_bool).unwrap_or(false);
    Ok((model, stream))
}

impl crate::config::Middleware for BedrockMiddleware {
    fn handle<'a>(
        &'a self,
        mut request: reqwest::Request,
        next: crate::client::Next<'a>,
    ) -> BoxFuture<'a, Result<reqwest::Response, crate::client::ClientError>> {
        Box::pin(async move {
            self.mutate_http_request(&mut request)
                .map_err(|err| crate::client::ClientError::Middleware(err.to_string()))?;
            next.run(request).await
        })
    }
}

fn should_rewrite_bedrock_endpoint(path: &str) -> bool {
    path == BEDROCK_MESSAGES_PATH || path == BEDROCK_COMPLETIONS_PATH
}

fn rewrite_bedrock_request_path(url: &mut Url, model: &str, stream: bool) -> BedrockResult<()> {
    let operation = if stream {
        "invoke-with-response-stream"
    } else {
        "invoke"
    };
    let mut segments = url.path_segments_mut().map_err(|_| {
        BedrockError::InvalidBody("URL cannot be a base for Bedrock path rewriting")
    })?;
    segments.clear();
    segments.push("model");
    segments.push(model);
    segments.push(operation);
    Ok(())
}

fn rewrite_bedrock_url_fallback(base_url: &str, model: &str, stream: bool) -> String {
    let operation = if stream {
        "invoke-with-response-stream"
    } else {
        "invoke"
    };
    let trimmed = base_url.trim_end_matches('/');
    format!(
        "{trimmed}/model/{}/{operation}",
        percent_encode_segment(model)
    )
}

fn percent_encode_segment(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        let is_unreserved =
            byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~');
        if is_unreserved {
            out.push(char::from(byte));
        } else {
            out.push('%');
            let upper = format!("{byte:02X}");
            out.push_str(&upper);
        }
    }
    out
}

fn body_as_object_mut(body: &mut Value) -> BedrockResult<&mut Map<String, Value>> {
    body.as_object_mut()
        .ok_or(BedrockError::InvalidBody("body must be an object"))
}

fn move_bedrock_beta_headers_from_map(
    headers: &mut HashMap<String, String>,
    body: &mut Value,
) -> BedrockResult<()> {
    let header_key = headers
        .keys()
        .find(|key| key.eq_ignore_ascii_case(BEDROCK_BETA_HEADER))
        .cloned();
    let Some(header_key) = header_key else {
        return Ok(());
    };
    let Some(raw) = headers.remove(&header_key) else {
        return Ok(());
    };
    let values = split_betas(&raw);
    if values.is_empty() {
        return Ok(());
    }
    set_betas_in_body(body, values)
}

fn move_bedrock_beta_headers_from_header_map(
    headers: &mut HeaderMap,
    body: &mut Value,
) -> BedrockResult<()> {
    let beta_name = HeaderName::from_static(BEDROCK_BETA_HEADER);
    let values: Vec<String> = headers
        .get_all(&beta_name)
        .iter()
        .flat_map(|value| {
            let raw = match value.to_str() {
                Ok(v) => v.to_string(),
                Err(_) => String::from_utf8_lossy(value.as_bytes()).into_owned(),
            };
            split_betas(&raw)
        })
        .collect();
    headers.remove(&beta_name);

    if values.is_empty() {
        return Ok(());
    }
    set_betas_in_body(body, values)
}

fn split_betas(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

fn set_betas_in_body(body: &mut Value, values: Vec<String>) -> BedrockResult<()> {
    let map = body_as_object_mut(body)?;
    map.insert(
        "anthropic_beta".to_string(),
        Value::Array(values.into_iter().map(Value::String).collect()),
    );
    Ok(())
}

fn read_json_body(request: &reqwest::Request) -> BedrockResult<Option<Value>> {
    let Some(body) = request.body() else {
        return Ok(None);
    };
    let Some(bytes) = body.as_bytes() else {
        return Err(BedrockError::InvalidBody(
            "request body is not a reusable byte buffer",
        ));
    };
    if bytes.is_empty() {
        return Ok(None);
    }
    let value: Value = serde_json::from_slice(bytes)?;
    Ok(Some(value))
}

fn write_json_body(request: &mut reqwest::Request, body: &Value) -> BedrockResult<()> {
    let payload = serde_json::to_vec(body)?;
    let content_length = payload.len().to_string();
    *request.body_mut() = Some(payload.into());
    request
        .headers_mut()
        .insert(CONTENT_LENGTH, HeaderValue::from_str(&content_length)?);
    Ok(())
}

fn copy_headers_for_signer(headers: &HeaderMap) -> HashMap<String, String> {
    let mut copied = HashMap::with_capacity(headers.len());
    for (name, value) in headers {
        let key = name.as_str().to_string();
        let value = match value.to_str() {
            Ok(raw) => raw.to_string(),
            Err(_) => String::from_utf8_lossy(value.as_bytes()).into_owned(),
        };
        copied.insert(key, value);
    }
    copied
}

fn apply_signer_headers(
    headers: &mut HeaderMap,
    signed_headers: &HashMap<String, String>,
) -> BedrockResult<()> {
    for (name, value) in signed_headers {
        let header_name = HeaderName::from_bytes(name.as_bytes()).map_err(|err| {
            BedrockError::Signer(format!("invalid signed header name {name:?}: {err}"))
        })?;
        let header_value = HeaderValue::from_str(value).map_err(|err| {
            BedrockError::Signer(format!("invalid signed header value for {name:?}: {err}"))
        })?;
        headers.insert(header_name, header_value);
    }
    Ok(())
}
