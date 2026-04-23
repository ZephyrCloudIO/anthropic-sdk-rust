use std::collections::HashMap;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use futures::future::BoxFuture;
use reqwest::header::{HeaderValue, CONTENT_LENGTH, CONTENT_TYPE};
use reqwest::Method;
use serde_json::{Map, Value};
use url::Url;

pub type VertexResult<T> = Result<T, VertexError>;

const VERTEX_VERSION: &str = "vertex-2023-10-16";
const VERTEX_MESSAGES_PATH: &str = "/v1/messages";
const VERTEX_COUNT_TOKENS_PATH: &str = "/v1/messages/count_tokens";

#[derive(Debug)]
#[non_exhaustive]
pub enum VertexError {
    MissingModel,
    MissingProjectId,
    InvalidBody(&'static str),
    Json(serde_json::Error),
    HeaderValue(reqwest::header::InvalidHeaderValue),
    Token(String),
    Auth(String),
}

impl Display for VertexError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingModel => write!(f, "vertex request is missing a model"),
            Self::MissingProjectId => write!(f, "vertex request is missing a project_id"),
            Self::InvalidBody(msg) => write!(f, "vertex request body is invalid: {msg}"),
            Self::Json(err) => write!(f, "vertex request body JSON error: {err}"),
            Self::HeaderValue(err) => write!(f, "vertex header value is invalid: {err}"),
            Self::Token(msg) => write!(f, "vertex token provider failed: {msg}"),
            Self::Auth(msg) => write!(f, "vertex authentication failed: {msg}"),
        }
    }
}

impl Error for VertexError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Json(err) => Some(err),
            Self::HeaderValue(err) => Some(err),
            Self::MissingModel
            | Self::MissingProjectId
            | Self::InvalidBody(_)
            | Self::Token(_)
            | Self::Auth(_) => None,
        }
    }
}

impl From<serde_json::Error> for VertexError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

impl From<reqwest::header::InvalidHeaderValue> for VertexError {
    fn from(value: reqwest::header::InvalidHeaderValue) -> Self {
        Self::HeaderValue(value)
    }
}

#[derive(Clone, Debug)]
pub struct VertexRequest {
    pub url: String,
    pub headers: HashMap<String, String>,
    pub body: Value,
}

impl VertexRequest {
    pub fn new(url: impl Into<String>, body: Value) -> Self {
        Self {
            url: url.into(),
            headers: HashMap::new(),
            body,
        }
    }
}

pub trait TokenProvider: Send + Sync {
    fn token<'a>(&'a self) -> Pin<Box<dyn Future<Output = VertexResult<String>> + Send + 'a>>;
}

#[derive(Clone)]
pub struct VertexMiddleware {
    pub region: String,
    pub project_id: String,
    pub token_provider: Arc<dyn TokenProvider>,
}

impl VertexMiddleware {
    pub fn new(
        region: impl Into<String>,
        project_id: impl Into<String>,
        token_provider: Arc<dyn TokenProvider>,
    ) -> Self {
        Self {
            region: region.into(),
            project_id: project_id.into(),
            token_provider,
        }
    }

    pub async fn apply(&self, mut request: VertexRequest) -> VertexResult<VertexRequest> {
        let (model, stream) = extract_vertex_model_and_stream(&request.body)?;
        request.url = rewrite_vertex_url_for_operation(
            &request.url,
            &self.project_id,
            &self.region,
            &model,
            if stream {
                "streamRawPredict"
            } else {
                "rawPredict"
            },
        );
        rewrite_vertex_body(&mut request.body)?;

        let token = self.token_provider.token().await?;
        request
            .headers
            .insert("authorization".to_string(), format!("Bearer {token}"));
        request
            .headers
            .entry("content-type".to_string())
            .or_insert_with(|| "application/json".to_string());

        Ok(request)
    }

    async fn mutate_http_request(&self, request: &mut reqwest::Request) -> VertexResult<()> {
        let endpoint = resolve_vertex_endpoint(request.method(), request.url().path());
        let mut body = read_json_body(request)?;

        if matches!(endpoint, VertexEndpoint::Messages) && body.is_none() {
            return Err(VertexError::InvalidBody(
                "request body is required for Vertex messages endpoint",
            ));
        }

        if let Some(body_value) = body.as_mut() {
            ensure_vertex_version(body_value)?;
            if matches!(endpoint, VertexEndpoint::Messages) {
                let (model, stream) = extract_vertex_model_and_stream(body_value)?;
                rewrite_vertex_request_path(
                    request.url_mut(),
                    &self.project_id,
                    &self.region,
                    &model,
                    if stream {
                        "streamRawPredict"
                    } else {
                        "rawPredict"
                    },
                )?;
                let map = body_as_object_mut(body_value)?;
                let _ = map.remove("model");
            } else if matches!(endpoint, VertexEndpoint::CountTokens) {
                rewrite_count_tokens_request_path(
                    request.url_mut(),
                    &self.project_id,
                    &self.region,
                )?;
            }
        } else if matches!(
            endpoint,
            VertexEndpoint::Messages | VertexEndpoint::CountTokens
        ) {
            return Err(VertexError::InvalidBody(
                "request body is required for Vertex endpoint rewrite",
            ));
        }

        let token = self.token_provider.token().await?;
        request.headers_mut().insert(
            "authorization",
            HeaderValue::from_str(&format!("Bearer {token}"))?,
        );

        if !request.headers().contains_key(CONTENT_TYPE) {
            request
                .headers_mut()
                .insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        }

        if let Some(body_value) = body.as_ref() {
            write_json_body(request, body_value)?;
        }

        Ok(())
    }
}

/// Determine the correct Vertex AI base URL for a region.
/// The "global" region uses a special URL without a region prefix.
pub fn vertex_base_url(region: &str) -> String {
    match region {
        "global" => "https://aiplatform.googleapis.com".to_string(),
        "us" => "https://aiplatform.us.rep.googleapis.com".to_string(),
        "eu" => "https://aiplatform.eu.rep.googleapis.com".to_string(),
        _ => format!("https://{}-aiplatform.googleapis.com", region),
    }
}

/// A [`TokenProvider`] implementation using Google Application Default Credentials
/// via the `yup-oauth2` crate.
///
/// This is available when the `vertex` feature is enabled.
#[cfg(feature = "vertex")]
pub struct GoogleDefaultTokenProvider {
    authenticator: yup_oauth2::authenticator::DefaultAuthenticator,
}

#[cfg(feature = "vertex")]
impl GoogleDefaultTokenProvider {
    /// Create a new provider by discovering Application Default Credentials.
    ///
    /// This will check `GOOGLE_APPLICATION_CREDENTIALS` for a service-account key
    /// file first, then fall back to GCE instance metadata.
    pub async fn new() -> Result<Self, VertexError> {
        let opts = yup_oauth2::ApplicationDefaultCredentialsFlowOpts::default();

        let authenticator =
            match yup_oauth2::ApplicationDefaultCredentialsAuthenticator::builder(opts).await {
                yup_oauth2::authenticator::ApplicationDefaultCredentialsTypes::InstanceMetadata(
                    auth,
                ) => auth
                    .build()
                    .await
                    .map_err(|e| VertexError::Auth(e.to_string()))?,
                yup_oauth2::authenticator::ApplicationDefaultCredentialsTypes::ServiceAccount(
                    auth,
                ) => auth
                    .build()
                    .await
                    .map_err(|e| VertexError::Auth(e.to_string()))?,
            };

        Ok(Self { authenticator })
    }
}

#[cfg(feature = "vertex")]
impl TokenProvider for GoogleDefaultTokenProvider {
    fn token<'a>(&'a self) -> Pin<Box<dyn Future<Output = VertexResult<String>> + Send + 'a>> {
        Box::pin(async move {
            let scopes = &["https://www.googleapis.com/auth/cloud-platform"];
            let access_token = self
                .authenticator
                .token(scopes)
                .await
                .map_err(|e| VertexError::Auth(e.to_string()))?;
            access_token
                .token()
                .map(|t| t.to_string())
                .ok_or_else(|| VertexError::Auth("no access token returned".to_string()))
        })
    }
}

#[cfg(feature = "vertex")]
impl VertexMiddleware {
    /// Create middleware that automatically discovers Google Application Default Credentials.
    ///
    /// The base URL is determined by the region: the `"global"` region uses
    /// `https://aiplatform.googleapis.com`, while all other regions use
    /// `https://{region}-aiplatform.googleapis.com`.
    pub async fn with_google_auth(
        region: impl Into<String>,
        project_id: impl Into<String>,
    ) -> Result<Self, VertexError> {
        let token_provider = GoogleDefaultTokenProvider::new().await?;
        let region = region.into();
        let project_id = project_id.into();
        Ok(Self::new(region, project_id, Arc::new(token_provider)))
    }
}

pub fn rewrite_vertex_url(base_url: &str, project_id: &str, region: &str, model: &str) -> String {
    rewrite_vertex_url_for_operation(base_url, project_id, region, model, "rawPredict")
}

pub fn rewrite_vertex_body(body: &mut Value) -> VertexResult<()> {
    ensure_vertex_version(body)?;
    let map = body_as_object_mut(body)?;
    let _ = map.remove("model");
    Ok(())
}

pub fn extract_vertex_model(body: &Value) -> VertexResult<String> {
    let map = body
        .as_object()
        .ok_or(VertexError::InvalidBody("body must be an object"))?;

    map.get("model")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .ok_or(VertexError::MissingModel)
}

pub fn extract_vertex_model_and_stream(body: &Value) -> VertexResult<(String, bool)> {
    let model = extract_vertex_model(body)?;
    let stream = body
        .as_object()
        .and_then(|map| map.get("stream"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    Ok((model, stream))
}

impl crate::config::Middleware for VertexMiddleware {
    fn handle<'a>(
        &'a self,
        mut request: reqwest::Request,
        next: crate::client::Next<'a>,
    ) -> BoxFuture<'a, Result<reqwest::Response, crate::client::ClientError>> {
        Box::pin(async move {
            self.mutate_http_request(&mut request)
                .await
                .map_err(|err| crate::client::ClientError::Middleware(err.to_string()))?;
            next.run(request).await
        })
    }
}

#[derive(Clone, Copy)]
enum VertexEndpoint {
    Messages,
    CountTokens,
    Other,
}

fn resolve_vertex_endpoint(method: &Method, path: &str) -> VertexEndpoint {
    if method == Method::POST && path == VERTEX_MESSAGES_PATH {
        VertexEndpoint::Messages
    } else if method == Method::POST && path == VERTEX_COUNT_TOKENS_PATH {
        VertexEndpoint::CountTokens
    } else {
        VertexEndpoint::Other
    }
}

fn rewrite_vertex_url_for_operation(
    base_url: &str,
    project_id: &str,
    region: &str,
    model: &str,
    operation: &str,
) -> String {
    match Url::parse(base_url) {
        Ok(mut url) => {
            match rewrite_vertex_request_path(&mut url, project_id, region, model, operation) {
                Ok(()) => url.to_string(),
                Err(_) => {
                    rewrite_vertex_url_fallback(base_url, project_id, region, model, operation)
                }
            }
        }
        Err(_) => rewrite_vertex_url_fallback(base_url, project_id, region, model, operation),
    }
}

fn rewrite_vertex_url_fallback(
    base_url: &str,
    project_id: &str,
    region: &str,
    model: &str,
    operation: &str,
) -> String {
    let trimmed = base_url.trim_end_matches('/');
    format!(
        "{trimmed}/v1/projects/{project_id}/locations/{region}/publishers/anthropic/models/{model}:{operation}"
    )
}

fn rewrite_vertex_request_path(
    url: &mut Url,
    project_id: &str,
    region: &str,
    model: &str,
    operation: &str,
) -> VertexResult<()> {
    if project_id.trim().is_empty() {
        return Err(VertexError::MissingProjectId);
    }
    let mut segments = url
        .path_segments_mut()
        .map_err(|_| VertexError::InvalidBody("URL cannot be a base for Vertex path rewriting"))?;
    segments.clear();
    segments.push("v1");
    segments.push("projects");
    segments.push(project_id);
    segments.push("locations");
    segments.push(region);
    segments.push("publishers");
    segments.push("anthropic");
    segments.push("models");
    segments.push(&format!("{model}:{operation}"));
    Ok(())
}

fn rewrite_count_tokens_request_path(
    url: &mut Url,
    project_id: &str,
    region: &str,
) -> VertexResult<()> {
    if project_id.trim().is_empty() {
        return Err(VertexError::MissingProjectId);
    }
    let mut segments = url
        .path_segments_mut()
        .map_err(|_| VertexError::InvalidBody("URL cannot be a base for Vertex path rewriting"))?;
    segments.clear();
    segments.push("v1");
    segments.push("projects");
    segments.push(project_id);
    segments.push("locations");
    segments.push(region);
    segments.push("publishers");
    segments.push("anthropic");
    segments.push("models");
    segments.push("count-tokens:rawPredict");
    Ok(())
}

fn ensure_vertex_version(body: &mut Value) -> VertexResult<()> {
    let map = body_as_object_mut(body)?;
    map.entry("anthropic_version".to_string())
        .or_insert_with(|| Value::String(VERTEX_VERSION.to_string()));
    Ok(())
}

fn body_as_object_mut(body: &mut Value) -> VertexResult<&mut Map<String, Value>> {
    body.as_object_mut()
        .ok_or(VertexError::InvalidBody("body must be an object"))
}

fn read_json_body(request: &reqwest::Request) -> VertexResult<Option<Value>> {
    let Some(body) = request.body() else {
        return Ok(None);
    };
    let Some(bytes) = body.as_bytes() else {
        return Err(VertexError::InvalidBody(
            "request body is not a reusable byte buffer",
        ));
    };
    if bytes.is_empty() {
        return Ok(None);
    }
    let value: Value = serde_json::from_slice(bytes)?;
    Ok(Some(value))
}

fn write_json_body(request: &mut reqwest::Request, body: &Value) -> VertexResult<()> {
    let payload = serde_json::to_vec(body)?;
    let content_length = payload.len().to_string();
    *request.body_mut() = Some(payload.into());
    request
        .headers_mut()
        .insert(CONTENT_LENGTH, HeaderValue::from_str(&content_length)?);
    Ok(())
}
