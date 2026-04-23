use std::collections::HashMap;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::sync::Arc;

use bytes::BytesMut;
use futures::future::BoxFuture;
use futures::Stream;
use futures::StreamExt;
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
#[non_exhaustive]
pub enum BedrockError {
    MissingModel,
    InvalidBody(&'static str),
    Json(serde_json::Error),
    HeaderValue(reqwest::header::InvalidHeaderValue),
    Signer(String),
    Config(String),
    EventStream(String),
}

impl Display for BedrockError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingModel => write!(f, "bedrock request is missing a model"),
            Self::InvalidBody(msg) => write!(f, "bedrock request body is invalid: {msg}"),
            Self::Json(err) => write!(f, "bedrock request body JSON error: {err}"),
            Self::HeaderValue(err) => write!(f, "bedrock header value is invalid: {err}"),
            Self::Signer(msg) => write!(f, "bedrock signer failed: {msg}"),
            Self::Config(msg) => write!(f, "bedrock configuration error: {msg}"),
            Self::EventStream(msg) => write!(f, "bedrock eventstream error: {msg}"),
        }
    }
}

impl Error for BedrockError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Json(err) => Some(err),
            Self::HeaderValue(err) => Some(err),
            Self::MissingModel
            | Self::InvalidBody(_)
            | Self::Signer(_)
            | Self::Config(_)
            | Self::EventStream(_) => None,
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
    pub base_url: Option<String>,
}

impl BedrockMiddleware {
    pub fn new(region: impl Into<String>) -> Self {
        Self {
            region: region.into(),
            signer: None,
            base_url: None,
        }
    }

    pub fn with_signer(mut self, signer: Arc<dyn BedrockSigner>) -> Self {
        self.signer = Some(signer);
        self
    }

    /// Load AWS default configuration and build middleware with SigV4 signing.
    #[cfg(feature = "bedrock")]
    pub async fn with_load_default_config(region: impl Into<String>) -> Result<Self, BedrockError> {
        let region = region.into();
        let signer = AwsSigV4Signer::from_env(&region).await?;
        let mut middleware = Self::new(&region);
        middleware.signer = Some(Arc::new(signer));
        middleware.base_url = Some(format!("https://bedrock-runtime.{}.amazonaws.com", region));
        Ok(middleware)
    }

    /// Build middleware from an existing AWS SDK config.
    #[cfg(feature = "bedrock")]
    pub fn with_config(sdk_config: &aws_config::SdkConfig) -> Result<Self, BedrockError> {
        let region = sdk_config
            .region()
            .ok_or_else(|| BedrockError::Config("No region in config".into()))?
            .to_string();
        let credentials_provider = sdk_config
            .credentials_provider()
            .ok_or_else(|| BedrockError::Config("No credentials in config".into()))?;
        let signer = AwsSigV4Signer::new(credentials_provider, &region);
        let mut middleware = Self::new(&region);
        middleware.signer = Some(Arc::new(signer));
        middleware.base_url = Some(format!("https://bedrock-runtime.{}.amazonaws.com", &region));
        Ok(middleware)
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

// ---------------------------------------------------------------------------
// BearerTokenSigner
// ---------------------------------------------------------------------------

/// A signer that uses a static bearer token for Bedrock authentication.
pub struct BearerTokenSigner {
    token: String,
}

impl BearerTokenSigner {
    pub fn new(token: impl Into<String>) -> Self {
        Self {
            token: token.into(),
        }
    }

    /// Create from the `AWS_BEARER_TOKEN_BEDROCK` environment variable.
    pub fn from_env() -> Result<Self, BedrockError> {
        let token = std::env::var("AWS_BEARER_TOKEN_BEDROCK")
            .map_err(|_| BedrockError::Config("AWS_BEARER_TOKEN_BEDROCK not set".into()))?;
        Ok(Self { token })
    }
}

impl BedrockSigner for BearerTokenSigner {
    fn sign(&self, request: &mut BedrockRequest) -> BedrockResult<()> {
        request.headers.insert(
            "authorization".to_string(),
            format!("Bearer {}", self.token),
        );
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// AwsSigV4Signer (behind "bedrock" feature)
// ---------------------------------------------------------------------------

#[cfg(feature = "bedrock")]
pub struct AwsSigV4Signer {
    credentials_provider: aws_credential_types::provider::SharedCredentialsProvider,
    region: String,
}

#[cfg(feature = "bedrock")]
impl AwsSigV4Signer {
    pub fn new(
        credentials_provider: aws_credential_types::provider::SharedCredentialsProvider,
        region: impl Into<String>,
    ) -> Self {
        Self {
            credentials_provider,
            region: region.into(),
        }
    }

    pub async fn from_env(region: impl Into<String>) -> Result<Self, BedrockError> {
        let config = aws_config::load_defaults(aws_config::BehaviorVersion::latest()).await;
        let credentials_provider = config
            .credentials_provider()
            .ok_or_else(|| BedrockError::Config("No AWS credentials found".into()))?;
        Ok(Self {
            credentials_provider,
            region: region.into(),
        })
    }
}

#[cfg(feature = "bedrock")]
impl BedrockSigner for AwsSigV4Signer {
    fn sign(&self, request: &mut BedrockRequest) -> BedrockResult<()> {
        use aws_credential_types::provider::ProvideCredentials;
        use aws_sigv4::http_request::{sign, SignableBody, SignableRequest, SigningSettings};
        use aws_sigv4::sign::v4;

        // Retrieve credentials synchronously. This is safe because we are
        // always called from within a tokio runtime (the Middleware trait's
        // handle method is async). Using `block_in_place` allows the current
        // thread to block without starving the runtime.
        let credentials = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current()
                .block_on(self.credentials_provider.provide_credentials())
        })
        .map_err(|err| BedrockError::Signer(format!("failed to get credentials: {err}")))?;

        // Credentials implements Into<Identity> (from aws_smithy_runtime_api).
        // We use type inference to avoid needing a direct dependency on
        // aws_smithy_runtime_api.
        let identity = credentials.into();

        let signing_settings = SigningSettings::default();
        let signing_params = v4::SigningParams::builder()
            .identity(&identity)
            .region(&self.region)
            .name("bedrock")
            .time(std::time::SystemTime::now())
            .settings(signing_settings)
            .build()
            .map_err(|err| {
                BedrockError::Signer(format!("failed to build signing params: {err}"))
            })?;

        let body_bytes = serde_json::to_vec(&request.body)
            .map_err(|err| BedrockError::Signer(format!("failed to serialize body: {err}")))?;

        let headers_vec: Vec<(&str, &str)> = request
            .headers
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();

        let signable_request = SignableRequest::new(
            "POST",
            &request.url,
            headers_vec.into_iter(),
            SignableBody::Bytes(&body_bytes),
        )
        .map_err(|err| BedrockError::Signer(format!("failed to create signable request: {err}")))?;

        let (signing_instructions, _signature) = sign(signable_request, &signing_params.into())
            .map_err(|err| BedrockError::Signer(format!("signing failed: {err}")))?
            .into_parts();

        // Apply signing headers to our BedrockRequest
        for (name, value) in signing_instructions.headers() {
            request.headers.insert(name.to_string(), value.to_string());
        }

        // Apply signing query params if any (unlikely for header-based signing)
        if !signing_instructions.params().is_empty() {
            let mut parsed_url = Url::parse(&request.url)
                .map_err(|err| BedrockError::Signer(format!("invalid URL for signing: {err}")))?;
            {
                let mut query_pairs = parsed_url.query_pairs_mut();
                for (name, value) in signing_instructions.params() {
                    query_pairs.append_pair(name, value);
                }
            }
            request.url = parsed_url.to_string();
        }

        Ok(())
    }
}

// ---------------------------------------------------------------------------
// EventstreamDecoder
// ---------------------------------------------------------------------------

/// Parsed headers from an AWS eventstream message.
#[derive(Debug, Default)]
struct EventstreamHeaders {
    message_type: Option<String>,
    event_type: Option<String>,
    exception_type: Option<String>,
    error_code: Option<String>,
    error_message: Option<String>,
}

/// Decoder for AWS binary eventstream format used by Bedrock streaming.
///
/// Bedrock streaming responses use `application/vnd.amazon.eventstream` format
/// instead of standard SSE. This decoder parses the binary protocol and yields
/// JSON payloads.
///
/// # Wire format
/// Each message: `[total_len: u32] [headers_len: u32] [prelude_crc: u32]
/// [headers...] [payload...] [message_crc: u32]`
pub struct EventstreamDecoder {
    _private: (),
}

impl EventstreamDecoder {
    pub fn new() -> Self {
        Self { _private: () }
    }

    /// Decode a continuous stream of eventstream messages from raw bytes.
    /// Returns parsed JSON payloads as they become available.
    pub fn decode_stream(
        byte_stream: impl Stream<Item = Result<bytes::Bytes, reqwest::Error>> + Send + 'static,
    ) -> impl Stream<Item = Result<String, BedrockError>> + Send {
        futures::stream::unfold(
            (
                Box::pin(byte_stream)
                    as std::pin::Pin<
                        Box<
                            dyn Stream<Item = Result<bytes::Bytes, reqwest::Error>>
                                + Send
                                + 'static,
                        >,
                    >,
                BytesMut::new(),
                Self::new(),
            ),
            |(mut stream, mut buffer, decoder)| async move {
                loop {
                    // Try to parse a complete message from the buffer
                    if buffer.len() >= 4 {
                        let total_len =
                            u32::from_be_bytes([buffer[0], buffer[1], buffer[2], buffer[3]])
                                as usize;

                        if total_len < 16 {
                            return Some((
                                Err(BedrockError::EventStream(
                                    "Invalid message: total length too small".into(),
                                )),
                                (stream, buffer, decoder),
                            ));
                        }

                        if buffer.len() >= total_len {
                            let message_bytes = buffer.split_to(total_len);
                            match decoder.decode_message(&message_bytes) {
                                Ok(Some(json)) => {
                                    return Some((Ok(json), (stream, buffer, decoder)))
                                }
                                Ok(None) => continue, // skip empty/non-chunk messages
                                Err(e) => return Some((Err(e), (stream, buffer, decoder))),
                            }
                        }
                    }

                    // Need more data from the stream
                    match stream.next().await {
                        Some(Ok(chunk)) => {
                            buffer.extend_from_slice(&chunk);
                            continue;
                        }
                        Some(Err(e)) => {
                            return Some((
                                Err(BedrockError::EventStream(e.to_string())),
                                (stream, buffer, decoder),
                            ));
                        }
                        None => return None, // stream ended
                    }
                }
            },
        )
    }

    /// Decode a single eventstream message from bytes.
    /// Returns the JSON payload string on success.
    pub fn decode_message(&self, data: &[u8]) -> Result<Option<String>, BedrockError> {
        if data.len() < 16 {
            return Err(BedrockError::EventStream("Message too short".into()));
        }

        // Parse prelude
        let total_len = u32::from_be_bytes([data[0], data[1], data[2], data[3]]) as usize;
        let headers_len = u32::from_be_bytes([data[4], data[5], data[6], data[7]]) as usize;

        if data.len() < total_len {
            return Err(BedrockError::EventStream("Incomplete message".into()));
        }

        // Skip prelude (12 bytes: total_len + headers_len + prelude_crc)
        let headers_start = 12;
        let payload_start = headers_start + headers_len;
        let payload_end = total_len.saturating_sub(4); // subtract message CRC

        if payload_start > payload_end || payload_end > data.len() {
            return Err(BedrockError::EventStream("Invalid message layout".into()));
        }

        // Parse all headers
        let header_bytes = &data[headers_start..payload_start];
        let headers = Self::parse_headers(header_bytes);

        // Check message type, mirroring the Go SDK's logic
        match headers.message_type.as_deref() {
            Some("event") => {
                // Only process "chunk" event types; skip others silently
                if headers.event_type.as_deref() != Some("chunk") {
                    return Ok(None);
                }

                let payload = &data[payload_start..payload_end];
                let text = String::from_utf8_lossy(payload);
                if text.is_empty() {
                    return Ok(None);
                }

                // Extract the "bytes" field from the chunk and base64-decode
                if let Ok(chunk) = serde_json::from_str::<serde_json::Value>(&text) {
                    if let Some(bytes_b64) = chunk.get("bytes").and_then(|v| v.as_str()) {
                        use base64::Engine;
                        let decoded = base64::engine::general_purpose::STANDARD
                            .decode(bytes_b64)
                            .map_err(|e| BedrockError::EventStream(e.to_string()))?;
                        let json_str = String::from_utf8(decoded)
                            .map_err(|e| BedrockError::EventStream(e.to_string()))?;
                        return Ok(Some(json_str));
                    }
                }
                Ok(Some(text.into_owned()))
            }
            Some("exception") => {
                let payload = &data[payload_start..payload_end];
                let exception_type = headers
                    .exception_type
                    .as_deref()
                    .unwrap_or("UnknownException");

                // Try to parse structured error info from payload
                if let Ok(err_info) = serde_json::from_slice::<Value>(payload) {
                    let error_code = err_info
                        .get("Code")
                        .or_else(|| err_info.get("__type"))
                        .and_then(|v| v.as_str())
                        .unwrap_or(exception_type);
                    let error_message = err_info
                        .get("Message")
                        .or_else(|| err_info.get("message"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("UnknownError");
                    Err(BedrockError::EventStream(format!(
                        "received exception {error_code}: {error_message}"
                    )))
                } else {
                    let text = String::from_utf8_lossy(payload);
                    Err(BedrockError::EventStream(format!(
                        "received exception {exception_type}: {text}"
                    )))
                }
            }
            Some("error") => {
                let error_code = headers.error_code.as_deref().unwrap_or("UnknownError");
                let error_message = headers.error_message.as_deref().unwrap_or("UnknownError");
                Err(BedrockError::EventStream(format!(
                    "received error {error_code}: {error_message}"
                )))
            }
            _ => {
                // Unknown message type -- try to process like an event for backward compat
                let payload = &data[payload_start..payload_end];
                let text = String::from_utf8_lossy(payload);
                if text.is_empty() {
                    Ok(None)
                } else {
                    // Extract the "bytes" field from the chunk and base64-decode
                    if let Ok(chunk) = serde_json::from_str::<serde_json::Value>(&text) {
                        if let Some(bytes_b64) = chunk.get("bytes").and_then(|v| v.as_str()) {
                            use base64::Engine;
                            let decoded = base64::engine::general_purpose::STANDARD
                                .decode(bytes_b64)
                                .map_err(|e| BedrockError::EventStream(e.to_string()))?;
                            let json_str = String::from_utf8(decoded)
                                .map_err(|e| BedrockError::EventStream(e.to_string()))?;
                            return Ok(Some(json_str));
                        }
                    }
                    Ok(Some(text.into_owned()))
                }
            }
        }
    }

    /// Parse all headers from the header section of an eventstream message.
    fn parse_headers(header_bytes: &[u8]) -> EventstreamHeaders {
        let mut result = EventstreamHeaders::default();
        let mut pos = 0;

        while pos < header_bytes.len() {
            // Name length (1 byte)
            if pos >= header_bytes.len() {
                break;
            }
            let name_len = header_bytes[pos] as usize;
            pos += 1;
            if pos + name_len > header_bytes.len() {
                break;
            }
            let name = String::from_utf8_lossy(&header_bytes[pos..pos + name_len]).into_owned();
            pos += name_len;

            // Header type (1 byte)
            if pos >= header_bytes.len() {
                break;
            }
            let header_type = header_bytes[pos];
            pos += 1;

            // Parse value based on type
            let value = match header_type {
                // Type 0: bool true (0 bytes value)
                0 => {
                    // bool true - no additional bytes
                    None
                }
                // Type 1: bool false (0 bytes value)
                1 => {
                    // bool false - no additional bytes
                    None
                }
                // Type 2: byte (1 byte)
                2 => {
                    if pos + 1 > header_bytes.len() {
                        break;
                    }
                    pos += 1;
                    None
                }
                // Type 3: short (2 bytes)
                3 => {
                    if pos + 2 > header_bytes.len() {
                        break;
                    }
                    pos += 2;
                    None
                }
                // Type 4: int (4 bytes)
                4 => {
                    if pos + 4 > header_bytes.len() {
                        break;
                    }
                    pos += 4;
                    None
                }
                // Type 5: long (8 bytes)
                5 => {
                    if pos + 8 > header_bytes.len() {
                        break;
                    }
                    pos += 8;
                    None
                }
                // Type 6: bytes (2-byte length prefix + data)
                6 => {
                    if pos + 2 > header_bytes.len() {
                        break;
                    }
                    let val_len =
                        u16::from_be_bytes([header_bytes[pos], header_bytes[pos + 1]]) as usize;
                    pos += 2;
                    if pos + val_len > header_bytes.len() {
                        break;
                    }
                    pos += val_len;
                    None
                }
                // Type 7: string (2-byte length prefix + data)
                7 => {
                    if pos + 2 > header_bytes.len() {
                        break;
                    }
                    let val_len =
                        u16::from_be_bytes([header_bytes[pos], header_bytes[pos + 1]]) as usize;
                    pos += 2;
                    if pos + val_len > header_bytes.len() {
                        break;
                    }
                    let value =
                        String::from_utf8_lossy(&header_bytes[pos..pos + val_len]).into_owned();
                    pos += val_len;
                    Some(value)
                }
                // Type 8: timestamp (8 bytes)
                8 => {
                    if pos + 8 > header_bytes.len() {
                        break;
                    }
                    pos += 8;
                    None
                }
                // Type 9: uuid (16 bytes)
                9 => {
                    if pos + 16 > header_bytes.len() {
                        break;
                    }
                    pos += 16;
                    None
                }
                // Unknown type -- cannot continue parsing
                _ => break,
            };

            // Store known header values
            if let Some(ref val) = value {
                match name.as_str() {
                    ":message-type" => result.message_type = Some(val.clone()),
                    ":event-type" => result.event_type = Some(val.clone()),
                    ":exception-type" => result.exception_type = Some(val.clone()),
                    ":error-code" => result.error_code = Some(val.clone()),
                    ":error-message" => result.error_message = Some(val.clone()),
                    _ => {}
                }
            }
        }

        result
    }
}

impl Default for EventstreamDecoder {
    fn default() -> Self {
        Self::new()
    }
}

/// Register the AWS eventstream decoder for Bedrock streaming responses.
/// Call this once at startup if using Bedrock streaming.
pub fn register_bedrock_decoder() {
    use crate::streaming::register_decoder;

    register_decoder(
        "application/vnd.amazon.eventstream",
        Arc::new(|response: reqwest::Response| {
            let byte_stream = response.bytes_stream();
            let json_stream = EventstreamDecoder::decode_stream(byte_stream);
            Box::pin(json_stream.map(|r| {
                r.map_err(|e| crate::streaming::sse::SseError::ServerError(e.to_string()))
            }))
        }),
    );
}
