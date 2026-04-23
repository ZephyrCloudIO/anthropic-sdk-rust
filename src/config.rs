use std::error::Error as StdError;
use std::fmt::{Display, Formatter};
use std::sync::Arc;
use std::time::Duration;

use futures::future::BoxFuture;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};

pub const DEFAULT_BASE_URL: &str = "https://api.anthropic.com";
pub const DEFAULT_MAX_RETRIES: u32 = 2;
pub const DEFAULT_TIMEOUT: Duration = Duration::ZERO; // No default timeout, matching Go SDK

#[derive(Debug)]
#[non_exhaustive]
pub enum ConfigError {
    InvalidHeaderName(reqwest::header::InvalidHeaderName),
    InvalidHeaderValue(reqwest::header::InvalidHeaderValue),
}

impl Display for ConfigError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidHeaderName(err) => write!(f, "invalid header name: {err}"),
            Self::InvalidHeaderValue(err) => write!(f, "invalid header value: {err}"),
        }
    }
}

impl StdError for ConfigError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Self::InvalidHeaderName(err) => Some(err),
            Self::InvalidHeaderValue(err) => Some(err),
        }
    }
}

impl From<reqwest::header::InvalidHeaderName> for ConfigError {
    fn from(value: reqwest::header::InvalidHeaderName) -> Self {
        Self::InvalidHeaderName(value)
    }
}

impl From<reqwest::header::InvalidHeaderValue> for ConfigError {
    fn from(value: reqwest::header::InvalidHeaderValue) -> Self {
        Self::InvalidHeaderValue(value)
    }
}

pub trait Middleware: Send + Sync {
    fn handle<'a>(
        &'a self,
        request: reqwest::Request,
        next: crate::client::Next<'a>,
    ) -> BoxFuture<'a, Result<reqwest::Response, crate::client::ClientError>>;
}

#[derive(Clone)]
pub struct RequestConfig {
    pub base_url: String,
    pub api_key: Option<String>,
    pub auth_token: Option<String>,
    pub max_retries: u32,
    pub timeout: Duration,
    pub http_client: reqwest::Client,
    pub default_headers: HeaderMap,
    pub default_query: Vec<(String, String)>,
    pub middlewares: Vec<Arc<dyn Middleware>>,
}

impl Default for RequestConfig {
    fn default() -> Self {
        Self {
            base_url: DEFAULT_BASE_URL.to_string(),
            api_key: None,
            auth_token: None,
            max_retries: DEFAULT_MAX_RETRIES,
            timeout: DEFAULT_TIMEOUT,
            http_client: reqwest::Client::new(),
            default_headers: HeaderMap::new(),
            default_query: Vec::new(),
            middlewares: Vec::new(),
        }
    }
}

impl RequestConfig {
    pub fn builder() -> RequestConfigBuilder {
        RequestConfigBuilder {
            inner: Self::default(),
        }
    }

    pub fn from_env() -> Self {
        let mut cfg = Self::default();

        if let Ok(value) = std::env::var("ANTHROPIC_BASE_URL") {
            if !value.trim().is_empty() {
                cfg.base_url = value;
            }
        }

        if let Ok(value) = std::env::var("ANTHROPIC_API_KEY") {
            if !value.trim().is_empty() {
                cfg.api_key = Some(value);
            }
        }

        if let Ok(value) = std::env::var("ANTHROPIC_AUTH_TOKEN") {
            if !value.trim().is_empty() {
                cfg.auth_token = Some(value);
            }
        }

        cfg
    }
}

pub struct RequestConfigBuilder {
    inner: RequestConfig,
}

impl RequestConfigBuilder {
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.inner.base_url = base_url.into();
        self
    }

    pub fn api_key(mut self, api_key: impl Into<String>) -> Self {
        self.inner.api_key = Some(api_key.into());
        self
    }

    pub fn auth_token(mut self, auth_token: impl Into<String>) -> Self {
        self.inner.auth_token = Some(auth_token.into());
        self
    }

    pub fn max_retries(mut self, max_retries: u32) -> Self {
        self.inner.max_retries = max_retries;
        self
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.inner.timeout = timeout;
        self
    }

    pub fn http_client(mut self, http_client: reqwest::Client) -> Self {
        self.inner.http_client = http_client;
        self
    }

    pub fn default_header(
        mut self,
        name: impl AsRef<str>,
        value: impl AsRef<str>,
    ) -> Result<Self, ConfigError> {
        let name = HeaderName::from_bytes(name.as_ref().as_bytes())?;
        let value = HeaderValue::from_str(value.as_ref())?;
        self.inner.default_headers.insert(name, value);
        Ok(self)
    }

    pub fn default_headers(mut self, headers: HeaderMap) -> Self {
        self.inner.default_headers = headers;
        self
    }

    pub fn default_query(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.inner.default_query.push((key.into(), value.into()));
        self
    }

    pub fn middleware(mut self, middleware: Arc<dyn Middleware>) -> Self {
        self.inner.middlewares.push(middleware);
        self
    }

    pub fn with_middleware<M>(mut self, middleware: M) -> Self
    where
        M: Middleware + 'static,
    {
        self.inner.middlewares.push(Arc::new(middleware));
        self
    }

    pub fn middlewares(mut self, middlewares: Vec<Arc<dyn Middleware>>) -> Self {
        self.inner.middlewares = middlewares;
        self
    }

    pub fn build(self) -> RequestConfig {
        self.inner
    }
}
