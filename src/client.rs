use std::error::Error as StdError;
use std::fmt::{Display, Formatter};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use reqwest::{Method, StatusCode, Url};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use crate::config::{ConfigError, RequestConfig};
use crate::services::{
    BetaService, CompletionService, MessageBatchService, MessageService, ModelService,
};

const ANTHROPIC_VERSION: &str = "2023-06-01";
const SDK_VERSION: &str = "1.27.1";

pub type Result<T> = std::result::Result<T, ClientError>;

#[derive(Debug)]
pub enum ClientError {
    Config(ConfigError),
    Url(url::ParseError),
    BuildRequest(reqwest::Error),
    Transport(reqwest::Error),
    Serialization(serde_json::Error),
    HeaderValue(reqwest::header::InvalidHeaderValue),
    MissingRequestClone,
    HttpStatus { status: StatusCode, body: String },
    Middleware(String),
}

impl Display for ClientError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Config(err) => write!(f, "config error: {err}"),
            Self::Url(err) => write!(f, "url error: {err}"),
            Self::BuildRequest(err) => write!(f, "request build error: {err}"),
            Self::Transport(err) => write!(f, "transport error: {err}"),
            Self::Serialization(err) => write!(f, "serialization error: {err}"),
            Self::HeaderValue(err) => write!(f, "invalid header value: {err}"),
            Self::MissingRequestClone => write!(f, "request body cannot be cloned for retry"),
            Self::HttpStatus { status, body } => {
                write!(f, "api request failed with status {status}: {body}")
            }
            Self::Middleware(msg) => write!(f, "middleware error: {msg}"),
        }
    }
}

impl StdError for ClientError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Self::Config(err) => Some(err),
            Self::Url(err) => Some(err),
            Self::BuildRequest(err) => Some(err),
            Self::Transport(err) => Some(err),
            Self::Serialization(err) => Some(err),
            Self::HeaderValue(err) => Some(err),
            Self::MissingRequestClone | Self::HttpStatus { .. } | Self::Middleware(_) => None,
        }
    }
}

impl From<ConfigError> for ClientError {
    fn from(value: ConfigError) -> Self {
        Self::Config(value)
    }
}

impl From<url::ParseError> for ClientError {
    fn from(value: url::ParseError) -> Self {
        Self::Url(value)
    }
}

impl From<serde_json::Error> for ClientError {
    fn from(value: serde_json::Error) -> Self {
        Self::Serialization(value)
    }
}

impl From<reqwest::header::InvalidHeaderValue> for ClientError {
    fn from(value: reqwest::header::InvalidHeaderValue) -> Self {
        Self::HeaderValue(value)
    }
}

#[derive(Clone, Default)]
pub struct RequestOptions {
    pub headers: HeaderMap,
    pub query: Vec<(String, String)>,
}

impl RequestOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_header(mut self, name: impl AsRef<str>, value: impl AsRef<str>) -> Result<Self> {
        let name = HeaderName::from_bytes(name.as_ref().as_bytes()).map_err(ConfigError::from)?;
        let value = HeaderValue::from_str(value.as_ref())?;
        self.headers.insert(name, value);
        Ok(self)
    }

    pub fn with_query(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.query.push((key.into(), value.into()));
        self
    }

    pub fn with_beta_flag(self) -> Self {
        self.with_query("beta", "true")
    }

    pub fn with_beta_header(mut self, beta: impl AsRef<str>) -> Result<Self> {
        let value = HeaderValue::from_str(beta.as_ref())?;
        self.headers.append("anthropic-beta", value);
        Ok(self)
    }
}

#[derive(Clone)]
pub struct Client {
    pub completions: CompletionService,
    pub messages: MessageService,
    pub models: ModelService,
    pub batches: MessageBatchService,
    pub beta: BetaService,
    inner: Arc<ClientInner>,
}

#[derive(Clone)]
pub struct ClientBuilder {
    config: RequestConfig,
}

#[derive(Clone)]
pub(crate) struct ClientInner {
    pub(crate) config: Arc<RequestConfig>,
}

#[derive(Clone, Copy)]
pub struct Next<'a> {
    client: &'a reqwest::Client,
    middlewares: &'a [Arc<dyn crate::config::Middleware>],
    index: usize,
}

impl<'a> Next<'a> {
    pub fn run(
        self,
        request: reqwest::Request,
    ) -> futures::future::BoxFuture<'a, Result<reqwest::Response>> {
        Box::pin(async move {
            if let Some(middleware) = self.middlewares.get(self.index) {
                let next = Next {
                    client: self.client,
                    middlewares: self.middlewares,
                    index: self.index + 1,
                };
                middleware.handle(request, next).await
            } else {
                self.client
                    .execute(request)
                    .await
                    .map_err(ClientError::Transport)
            }
        })
    }
}

impl ClientBuilder {
    pub fn new() -> Self {
        Self {
            config: RequestConfig::from_env(),
        }
    }

    pub fn from_config(config: RequestConfig) -> Self {
        Self { config }
    }

    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.config.base_url = base_url.into();
        self
    }

    pub fn api_key(mut self, api_key: impl Into<String>) -> Self {
        self.config.api_key = Some(api_key.into());
        self
    }

    pub fn auth_token(mut self, auth_token: impl Into<String>) -> Self {
        self.config.auth_token = Some(auth_token.into());
        self
    }

    pub fn max_retries(mut self, max_retries: u32) -> Self {
        self.config.max_retries = max_retries;
        self
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.config.timeout = timeout;
        self
    }

    pub fn http_client(mut self, client: reqwest::Client) -> Self {
        self.config.http_client = client;
        self
    }

    pub fn default_header(mut self, name: impl AsRef<str>, value: impl AsRef<str>) -> Result<Self> {
        let header_name =
            HeaderName::from_bytes(name.as_ref().as_bytes()).map_err(ConfigError::from)?;
        let header_value = HeaderValue::from_str(value.as_ref())?;
        self.config
            .default_headers
            .insert(header_name, header_value);
        Ok(self)
    }

    pub fn default_query(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.config.default_query.push((key.into(), value.into()));
        self
    }

    pub fn middleware(mut self, middleware: Arc<dyn crate::config::Middleware>) -> Self {
        self.config.middlewares.push(middleware);
        self
    }

    pub fn with_middleware<M>(mut self, middleware: M) -> Self
    where
        M: crate::config::Middleware + 'static,
    {
        self.config.middlewares.push(Arc::new(middleware));
        self
    }

    pub fn build(self) -> Client {
        Client::from_config(self.config)
    }
}

impl Default for ClientBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl Client {
    pub fn new(api_key: impl Into<String>) -> Self {
        Self::builder().api_key(api_key).build()
    }

    pub fn builder() -> ClientBuilder {
        ClientBuilder::new()
    }

    pub fn from_config(config: RequestConfig) -> Self {
        let inner = Arc::new(ClientInner {
            config: Arc::new(config),
        });

        Self {
            completions: CompletionService::new(inner.clone()),
            messages: MessageService::new(inner.clone()),
            models: ModelService::new(inner.clone()),
            batches: MessageBatchService::new(inner.clone()),
            beta: BetaService::new(inner.clone()),
            inner,
        }
    }

    pub async fn get_json<T>(&self, path: &str) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.get_json_with_options(path, RequestOptions::new())
            .await
    }

    pub async fn get_json_with_options<T>(&self, path: &str, options: RequestOptions) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.inner
            .request_json(Method::GET, path, None, options, Some("application/json"))
            .await
    }

    pub async fn get<T>(&self, path: &str) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.get_json(path).await
    }

    pub async fn post_json<B, T>(&self, path: &str, body: &B) -> Result<T>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        self.post_json_with_options(path, body, RequestOptions::new())
            .await
    }

    pub async fn post_json_with_options<B, T>(
        &self,
        path: &str,
        body: &B,
        options: RequestOptions,
    ) -> Result<T>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        let body = serde_json::to_value(body)?;
        self.inner
            .request_json(
                Method::POST,
                path,
                Some(body),
                options,
                Some("application/json"),
            )
            .await
    }

    pub async fn post<B, T>(&self, path: &str, body: &B) -> Result<T>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        self.post_json(path, body).await
    }

    pub async fn delete_json<T>(&self, path: &str) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.delete_json_with_options(path, RequestOptions::new())
            .await
    }

    pub async fn delete_json_with_options<T>(
        &self,
        path: &str,
        options: RequestOptions,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.inner
            .request_json(
                Method::DELETE,
                path,
                None,
                options,
                Some("application/json"),
            )
            .await
    }

    pub async fn delete<T>(&self, path: &str) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.delete_json(path).await
    }

    pub async fn post_sse<B>(&self, path: &str, body: &B) -> Result<reqwest::Response>
    where
        B: Serialize + ?Sized,
    {
        self.post_sse_with_options(path, body, RequestOptions::new())
            .await
    }

    pub async fn post_sse_with_options<B>(
        &self,
        path: &str,
        body: &B,
        options: RequestOptions,
    ) -> Result<reqwest::Response>
    where
        B: Serialize + ?Sized,
    {
        let body = serde_json::to_value(body)?;
        self.inner
            .request_raw(
                Method::POST,
                path,
                Some(body),
                options,
                Some("text/event-stream"),
            )
            .await
    }
}

impl ClientInner {
    pub(crate) async fn request_json<T>(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
        options: RequestOptions,
        accept: Option<&str>,
    ) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let response = self
            .request_raw(method, path, body, options, accept)
            .await?;
        let status = response.status();
        let bytes = response.bytes().await.map_err(ClientError::Transport)?;

        if !status.is_success() {
            let body = String::from_utf8_lossy(&bytes).to_string();
            return Err(ClientError::HttpStatus { status, body });
        }

        serde_json::from_slice(&bytes).map_err(ClientError::Serialization)
    }

    pub(crate) async fn request_raw(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
        options: RequestOptions,
        accept: Option<&str>,
    ) -> Result<reqwest::Response> {
        let url = self.resolve_url(path)?;

        let mut builder = self
            .config
            .http_client
            .request(method, url)
            .timeout(self.config.timeout);

        if let Some(ref payload) = body {
            builder = builder.json(payload);
        }

        builder = builder
            .query(&self.config.default_query)
            .query(&options.query);

        let mut headers = self.config.default_headers.clone();
        headers.extend(options.headers);
        apply_telemetry_headers(&mut headers)?;
        apply_auth_headers(&self.config, &mut headers)?;

        if let Some(accept) = accept {
            headers.insert("accept", HeaderValue::from_str(accept)?);
        }

        if self.config.timeout != Duration::ZERO {
            let timeout_secs = self.config.timeout.as_secs().to_string();
            headers.insert("x-stainless-timeout", HeaderValue::from_str(&timeout_secs)?);
        }

        builder = builder.headers(headers);

        let request = builder.build().map_err(ClientError::BuildRequest)?;
        self.execute_with_retry(request).await
    }

    async fn execute_with_retry(&self, request: reqwest::Request) -> Result<reqwest::Response> {
        let max_retries = self.config.max_retries;

        for attempt in 0..=max_retries {
            let mut req = request
                .try_clone()
                .ok_or(ClientError::MissingRequestClone)?;
            req.headers_mut().insert(
                "x-stainless-retry-count",
                HeaderValue::from_str(&attempt.to_string())?,
            );

            let response = self.execute_with_middlewares(req).await;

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
                    return Err(ClientError::Transport(err));
                }
                Err(err) => return Err(err),
            }
        }

        Err(ClientError::MissingRequestClone)
    }

    async fn execute_with_middlewares(
        &self,
        request: reqwest::Request,
    ) -> Result<reqwest::Response> {
        let next = Next {
            client: &self.config.http_client,
            middlewares: &self.config.middlewares,
            index: 0,
        };
        next.run(request).await
    }

    fn resolve_url(&self, path: &str) -> Result<Url> {
        let base = Url::parse(&self.config.base_url)?;
        let trimmed = path.trim_start_matches('/');
        base.join(trimmed).map_err(ClientError::Url)
    }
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
    status == StatusCode::REQUEST_TIMEOUT
        || status == StatusCode::CONFLICT
        || status == StatusCode::TOO_MANY_REQUESTS
        || status.is_server_error()
}

fn parse_retry_after(response: &reqwest::Response) -> Option<Duration> {
    if let Some(value) = response.headers().get("retry-after-ms") {
        if let Ok(value) = value.to_str() {
            if let Some(delay) = parse_retry_after_numeric(value, 0.001) {
                return Some(delay);
            }
        }
    }

    if let Some(value) = response.headers().get("retry-after") {
        if let Ok(value) = value.to_str() {
            if let Some(delay) = parse_retry_after_numeric(value, 1.0) {
                return Some(delay);
            }

            if let Some(delay) = parse_retry_after_http_date(value) {
                return Some(delay);
            }
        }
    }

    None
}

fn parse_retry_after_numeric(value: &str, seconds_per_unit: f64) -> Option<Duration> {
    let parsed = value.parse::<f64>().ok()?;
    if !parsed.is_finite() || !seconds_per_unit.is_finite() || seconds_per_unit <= 0.0 {
        return None;
    }

    let seconds = parsed * seconds_per_unit;
    if !seconds.is_finite() {
        return Some(Duration::MAX);
    }
    if seconds <= 0.0 {
        return Some(Duration::ZERO);
    }

    match Duration::try_from_secs_f64(seconds) {
        Ok(duration) => Some(duration),
        Err(_) => Some(Duration::MAX),
    }
}

fn parse_retry_after_http_date(value: &str) -> Option<Duration> {
    let retry_at = parse_rfc1123_http_date(value)?;
    Some(
        retry_at
            .duration_since(SystemTime::now())
            .unwrap_or(Duration::ZERO),
    )
}

fn parse_rfc1123_http_date(value: &str) -> Option<SystemTime> {
    let (_, datetime) = value.split_once(',')?;
    let mut parts = datetime.split_whitespace();

    let day = parts.next()?.parse::<u32>().ok()?;
    let month = parse_rfc1123_month(parts.next()?)?;
    let year = parts.next()?.parse::<i32>().ok()?;
    let (hour, minute, second) = parse_rfc1123_time(parts.next()?)?;
    let timezone = parts.next()?;

    if parts.next().is_some() || !timezone.eq_ignore_ascii_case("gmt") {
        return None;
    }

    let days = days_since_unix_epoch(year, month, day)?;
    let seconds_of_day = u64::from(hour)
        .checked_mul(3_600)?
        .checked_add(u64::from(minute).checked_mul(60)?)?
        .checked_add(u64::from(second))?;
    let seconds_of_day = i64::try_from(seconds_of_day).ok()?;
    let unix_seconds = days.checked_mul(86_400)?.checked_add(seconds_of_day)?;

    if unix_seconds >= 0 {
        UNIX_EPOCH.checked_add(Duration::from_secs(unix_seconds as u64))
    } else {
        UNIX_EPOCH.checked_sub(Duration::from_secs(unix_seconds.unsigned_abs()))
    }
}

fn parse_rfc1123_time(value: &str) -> Option<(u8, u8, u8)> {
    let mut components = value.split(':');
    let hour = components.next()?.parse::<u8>().ok()?;
    let minute = components.next()?.parse::<u8>().ok()?;
    let second = components.next()?.parse::<u8>().ok()?;
    if components.next().is_some() || hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    Some((hour, minute, second))
}

fn parse_rfc1123_month(value: &str) -> Option<u32> {
    match value.to_ascii_lowercase().as_str() {
        "jan" => Some(1),
        "feb" => Some(2),
        "mar" => Some(3),
        "apr" => Some(4),
        "may" => Some(5),
        "jun" => Some(6),
        "jul" => Some(7),
        "aug" => Some(8),
        "sep" => Some(9),
        "oct" => Some(10),
        "nov" => Some(11),
        "dec" => Some(12),
        _ => None,
    }
}

fn days_since_unix_epoch(year: i32, month: u32, day: u32) -> Option<i64> {
    if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month)? {
        return None;
    }

    let adjusted_year = if month <= 2 { year - 1 } else { year };
    let era = if adjusted_year >= 0 {
        adjusted_year / 400
    } else {
        (adjusted_year - 399) / 400
    };
    let yoe = adjusted_year - era * 400;
    let month_prime = month as i32 + if month > 2 { -3 } else { 9 };
    let day_of_year = (153 * month_prime + 2) / 5 + day as i32 - 1;
    let day_of_era = yoe * 365 + yoe / 4 - yoe / 100 + day_of_year;
    Some(i64::from(era) * 146_097 + i64::from(day_of_era) - 719_468)
}

fn days_in_month(year: i32, month: u32) -> Option<u32> {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        4 | 6 | 9 | 11 => Some(30),
        2 => Some(if is_leap_year(year) { 29 } else { 28 }),
        _ => None,
    }
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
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
