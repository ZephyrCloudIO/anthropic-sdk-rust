//! Helpers for Anthropic's AWS-hosted API surfaces.

use std::env;

use reqwest::header::HeaderValue;

use super::bedrock::{BedrockError, BedrockResult};
use crate::{Client, RequestConfig};

const AWS_GATEWAY_SERVICE_NAME: &str = "aws-external-anthropic";
const BEDROCK_MANTLE_SERVICE_NAME: &str = "bedrock-mantle";
const AWS_GATEWAY_API_KEY_ENV: &str = "ANTHROPIC_AWS_API_KEY";
const AWS_GATEWAY_WORKSPACE_ID_ENV: &str = "ANTHROPIC_AWS_WORKSPACE_ID";
const AWS_GATEWAY_BASE_URL_ENV: &str = "ANTHROPIC_AWS_BASE_URL";
const BEDROCK_MANTLE_API_KEY_ENV: &str = "AWS_BEARER_TOKEN_BEDROCK";
const BEDROCK_MANTLE_BASE_URL_ENV: &str = "ANTHROPIC_BEDROCK_MANTLE_BASE_URL";

/// Configuration for the Anthropic AWS gateway.
#[derive(Clone, Debug, Default)]
pub struct AwsGatewayConfig {
    /// Anthropic API key for `x-api-key` authentication.
    pub api_key: Option<String>,
    /// AWS access key ID for SigV4 authentication.
    pub aws_access_key: Option<String>,
    /// AWS secret access key for SigV4 authentication.
    pub aws_secret_access_key: Option<String>,
    /// Optional AWS session token for temporary credentials.
    pub aws_session_token: Option<String>,
    /// AWS shared config profile name.
    pub aws_profile: Option<String>,
    /// AWS region used for URL derivation and SigV4 signing.
    pub aws_region: Option<String>,
    /// Workspace ID sent as `anthropic-workspace-id`.
    pub workspace_id: Option<String>,
    /// Override for the AWS gateway base URL.
    pub base_url: Option<String>,
    /// Skip gateway-specific authentication and workspace ID validation.
    pub skip_auth: bool,
}

/// Configuration for Anthropic Bedrock Mantle.
#[derive(Clone, Debug, Default)]
pub struct BedrockMantleConfig {
    /// Bearer token used for Mantle API key authentication.
    pub api_key: Option<String>,
    /// AWS access key ID for SigV4 authentication.
    pub aws_access_key: Option<String>,
    /// AWS secret access key for SigV4 authentication.
    pub aws_secret_access_key: Option<String>,
    /// Optional AWS session token for temporary credentials.
    pub aws_session_token: Option<String>,
    /// AWS shared config profile name.
    pub aws_profile: Option<String>,
    /// AWS region used for URL derivation and SigV4 signing.
    pub aws_region: Option<String>,
    /// Override for the Bedrock Mantle base URL.
    pub base_url: Option<String>,
    /// Skip Mantle-specific authentication.
    pub skip_auth: bool,
}

#[derive(Clone, Debug)]
struct ResolvedAwsConfig {
    region: Option<String>,
    base_url: String,
    api_key: Option<String>,
    workspace_id: Option<String>,
    use_sigv4: bool,
    skip_auth: bool,
}

#[derive(Clone, Copy, Debug)]
struct ResolveParams {
    env_api_key: Option<&'static str>,
    env_api_key_fallback: Option<&'static str>,
    env_workspace_id: Option<&'static str>,
    env_base_url: &'static str,
    derive_base_url: fn(&str) -> String,
    service_name: &'static str,
    use_bearer_auth: bool,
}

/// Return the default Anthropic AWS gateway base URL for an AWS region.
pub fn aws_gateway_base_url(region: &str) -> String {
    format!("https://aws-external-anthropic.{region}.api.aws")
}

/// Return the default Bedrock Mantle base URL for an AWS region.
pub fn bedrock_mantle_base_url(region: &str) -> String {
    format!("https://bedrock-mantle.{region}.api.aws/anthropic")
}

/// Create a [`Client`] configured for Anthropic's AWS gateway.
///
/// This helper intentionally starts from [`RequestConfig::default`] instead of
/// [`RequestConfig::from_env`], so the standard Anthropic environment variables
/// do not affect AWS gateway clients.
pub async fn new_aws_gateway_client(config: AwsGatewayConfig) -> BedrockResult<Client> {
    let params = ResolveParams {
        env_api_key: Some(AWS_GATEWAY_API_KEY_ENV),
        env_api_key_fallback: None,
        env_workspace_id: Some(AWS_GATEWAY_WORKSPACE_ID_ENV),
        env_base_url: AWS_GATEWAY_BASE_URL_ENV,
        derive_base_url: aws_gateway_base_url,
        service_name: AWS_GATEWAY_SERVICE_NAME,
        use_bearer_auth: false,
    };
    let resolved = resolve_aws_gateway_config(&config, params)?;
    let request_config = build_request_config(
        resolved,
        AuthConfig {
            aws_access_key: config.aws_access_key,
            aws_secret_access_key: config.aws_secret_access_key,
            aws_session_token: config.aws_session_token,
            aws_profile: config.aws_profile,
        },
        params,
    )
    .await?;
    Ok(Client::from_config(request_config))
}

/// Create a [`Client`] configured for Anthropic Bedrock Mantle.
///
/// Bedrock Mantle currently supports the Messages API and beta Messages API.
pub async fn new_bedrock_mantle_client(config: BedrockMantleConfig) -> BedrockResult<Client> {
    let params = ResolveParams {
        env_api_key: Some(BEDROCK_MANTLE_API_KEY_ENV),
        env_api_key_fallback: Some(AWS_GATEWAY_API_KEY_ENV),
        env_workspace_id: None,
        env_base_url: BEDROCK_MANTLE_BASE_URL_ENV,
        derive_base_url: bedrock_mantle_base_url,
        service_name: BEDROCK_MANTLE_SERVICE_NAME,
        use_bearer_auth: true,
    };
    let resolved = resolve_bedrock_mantle_config(&config, params)?;
    let request_config = build_request_config(
        resolved,
        AuthConfig {
            aws_access_key: config.aws_access_key,
            aws_secret_access_key: config.aws_secret_access_key,
            aws_session_token: config.aws_session_token,
            aws_profile: config.aws_profile,
        },
        params,
    )
    .await?;
    Ok(Client::from_config(request_config))
}

fn resolve_aws_gateway_config(
    config: &AwsGatewayConfig,
    params: ResolveParams,
) -> BedrockResult<ResolvedAwsConfig> {
    resolve_config(
        ResolveInput {
            api_key: config.api_key.as_deref(),
            aws_access_key: config.aws_access_key.as_deref(),
            aws_secret_access_key: config.aws_secret_access_key.as_deref(),
            aws_profile: config.aws_profile.as_deref(),
            aws_region: config.aws_region.as_deref(),
            workspace_id: config.workspace_id.as_deref(),
            base_url: config.base_url.as_deref(),
            skip_auth: config.skip_auth,
        },
        params,
    )
}

fn resolve_bedrock_mantle_config(
    config: &BedrockMantleConfig,
    params: ResolveParams,
) -> BedrockResult<ResolvedAwsConfig> {
    resolve_config(
        ResolveInput {
            api_key: config.api_key.as_deref(),
            aws_access_key: config.aws_access_key.as_deref(),
            aws_secret_access_key: config.aws_secret_access_key.as_deref(),
            aws_profile: config.aws_profile.as_deref(),
            aws_region: config.aws_region.as_deref(),
            workspace_id: None,
            base_url: config.base_url.as_deref(),
            skip_auth: config.skip_auth,
        },
        params,
    )
}

#[derive(Clone, Copy)]
struct ResolveInput<'a> {
    api_key: Option<&'a str>,
    aws_access_key: Option<&'a str>,
    aws_secret_access_key: Option<&'a str>,
    aws_profile: Option<&'a str>,
    aws_region: Option<&'a str>,
    workspace_id: Option<&'a str>,
    base_url: Option<&'a str>,
    skip_auth: bool,
}

fn resolve_config(
    input: ResolveInput<'_>,
    params: ResolveParams,
) -> BedrockResult<ResolvedAwsConfig> {
    let region = first_non_empty([
        input.aws_region,
        env_non_empty("AWS_REGION").as_deref(),
        env_non_empty("AWS_DEFAULT_REGION").as_deref(),
    ]);

    let base_url = first_non_empty([
        input.base_url,
        env_non_empty(params.env_base_url).as_deref(),
        region.as_deref().map(params.derive_base_url).as_deref(),
    ])
    .ok_or_else(|| {
        BedrockError::Config(format!(
            "no base URL found; set base_url or aws_region, or set {env} or AWS_REGION",
            env = params.env_base_url
        ))
    })?;

    let workspace_id = first_non_empty([
        input.workspace_id,
        params.env_workspace_id.and_then(env_non_empty).as_deref(),
    ]);

    if !input.skip_auth && params.env_workspace_id.is_some() && workspace_id.is_none() {
        let env_name = params
            .env_workspace_id
            .unwrap_or(AWS_GATEWAY_WORKSPACE_ID_ENV);
        return Err(BedrockError::Config(format!(
            "no workspace ID found; set workspace_id or set the {env_name} environment variable"
        )));
    }

    let mut api_key = None;
    let mut use_sigv4 = false;

    if !input.skip_auth {
        let has_explicit_aws_credentials = non_empty(input.aws_access_key).is_some()
            && non_empty(input.aws_secret_access_key).is_some();
        if let Some(value) = non_empty(input.api_key) {
            api_key = Some(value.to_owned());
        } else if has_explicit_aws_credentials || non_empty(input.aws_profile).is_some() {
            use_sigv4 = true;
        } else if let Some(value) = env_lookup(params.env_api_key, params.env_api_key_fallback) {
            api_key = Some(value);
        } else {
            use_sigv4 = true;
        }

        if use_sigv4 && region.is_none() {
            return Err(BedrockError::Config(
                "no AWS region found; set aws_region or set the AWS_REGION environment variable"
                    .to_string(),
            ));
        }
    }

    Ok(ResolvedAwsConfig {
        region,
        base_url,
        api_key,
        workspace_id,
        use_sigv4,
        skip_auth: input.skip_auth,
    })
}

#[cfg_attr(not(feature = "aws"), allow(dead_code))]
struct AuthConfig {
    aws_access_key: Option<String>,
    aws_secret_access_key: Option<String>,
    aws_session_token: Option<String>,
    aws_profile: Option<String>,
}

async fn build_request_config(
    resolved: ResolvedAwsConfig,
    auth: AuthConfig,
    params: ResolveParams,
) -> BedrockResult<RequestConfig> {
    let mut config = RequestConfig {
        base_url: resolved.base_url,
        ..RequestConfig::default()
    };

    if resolved.skip_auth {
        return Ok(config);
    }

    if let Some(api_key) = resolved.api_key {
        if params.use_bearer_auth {
            config.auth_token = Some(api_key);
        } else {
            config.api_key = Some(api_key);
        }
    }

    if let Some(workspace_id) = resolved.workspace_id {
        config.default_headers.insert(
            "anthropic-workspace-id",
            HeaderValue::from_str(&workspace_id)?,
        );
    }

    if resolved.use_sigv4 {
        let region = resolved.region.ok_or_else(|| {
            BedrockError::Config("no AWS region found for SigV4 signing".to_string())
        })?;
        let middleware = build_sigv4_middleware(auth, region, params.service_name).await?;
        config.middlewares.push(middleware);
    }

    Ok(config)
}

fn first_non_empty<const N: usize>(values: [Option<&str>; N]) -> Option<String> {
    values
        .into_iter()
        .flatten()
        .find_map(|value| non_empty(Some(value)).map(ToOwned::to_owned))
}

fn non_empty(value: Option<&str>) -> Option<&str> {
    value.and_then(|value| {
        let trimmed = value.trim();
        (!trimmed.is_empty()).then_some(trimmed)
    })
}

fn env_non_empty(name: &str) -> Option<String> {
    env::var(name).ok().and_then(|value| {
        let trimmed = value.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    })
}

fn env_lookup(primary: Option<&str>, fallback: Option<&str>) -> Option<String> {
    primary
        .and_then(env_non_empty)
        .or_else(|| fallback.and_then(env_non_empty))
}

#[cfg(feature = "aws")]
async fn build_sigv4_middleware(
    auth: AuthConfig,
    region: String,
    service_name: &'static str,
) -> BedrockResult<std::sync::Arc<dyn crate::config::Middleware>> {
    use aws_credential_types::provider::{ProvideCredentials, SharedCredentialsProvider};

    let credentials_provider = if let (Some(access_key), Some(secret_access_key)) = (
        auth.aws_access_key.filter(|value| !value.trim().is_empty()),
        auth.aws_secret_access_key
            .filter(|value| !value.trim().is_empty()),
    ) {
        let credentials = aws_credential_types::Credentials::new(
            access_key,
            secret_access_key,
            auth.aws_session_token
                .filter(|value| !value.trim().is_empty()),
            None,
            "anthropic-sdk-rust",
        );
        SharedCredentialsProvider::new(credentials)
    } else {
        let mut loader = aws_config::defaults(aws_config::BehaviorVersion::latest())
            .region(aws_config::Region::new(region.clone()));
        if let Some(profile) = auth.aws_profile.filter(|value| !value.trim().is_empty()) {
            loader = loader.profile_name(profile);
        }
        let sdk_config = loader.load().await;
        sdk_config
            .credentials_provider()
            .ok_or_else(|| BedrockError::Config("no AWS credentials found".to_string()))?
    };

    credentials_provider
        .provide_credentials()
        .await
        .map_err(|err| BedrockError::Config(format!("failed to resolve AWS credentials: {err}")))?;

    Ok(std::sync::Arc::new(AwsSigV4HttpMiddleware {
        credentials_provider,
        region,
        service_name,
    }))
}

#[cfg(not(feature = "aws"))]
async fn build_sigv4_middleware(
    _auth: AuthConfig,
    _region: String,
    _service_name: &'static str,
) -> BedrockResult<std::sync::Arc<dyn crate::config::Middleware>> {
    Err(BedrockError::Config(
        "SigV4 authentication requires enabling the `aws` or `bedrock` feature".to_string(),
    ))
}

#[cfg(feature = "aws")]
struct AwsSigV4HttpMiddleware {
    credentials_provider: aws_credential_types::provider::SharedCredentialsProvider,
    region: String,
    service_name: &'static str,
}

#[cfg(feature = "aws")]
impl crate::config::Middleware for AwsSigV4HttpMiddleware {
    fn handle<'a>(
        &'a self,
        mut request: reqwest::Request,
        next: crate::client::Next<'a>,
    ) -> futures::future::BoxFuture<'a, Result<reqwest::Response, crate::client::ClientError>> {
        Box::pin(async move {
            self.sign_request(&mut request)
                .await
                .map_err(|err| crate::client::ClientError::Middleware(err.to_string()))?;
            next.run(request).await
        })
    }
}

#[cfg(feature = "aws")]
impl AwsSigV4HttpMiddleware {
    async fn sign_request(&self, request: &mut reqwest::Request) -> BedrockResult<()> {
        use aws_credential_types::provider::ProvideCredentials;
        use aws_sigv4::http_request::{sign, SignableBody, SignableRequest, SigningSettings};
        use aws_sigv4::sign::v4;

        let credentials = self
            .credentials_provider
            .provide_credentials()
            .await
            .map_err(|err| BedrockError::Signer(format!("failed to get credentials: {err}")))?;
        let identity = credentials.into();
        let signing_params = v4::SigningParams::builder()
            .identity(&identity)
            .region(&self.region)
            .name(self.service_name)
            .time(std::time::SystemTime::now())
            .settings(SigningSettings::default())
            .build()
            .map_err(|err| {
                BedrockError::Signer(format!("failed to build signing params: {err}"))
            })?;

        let body_bytes = request_body_bytes(request)?;
        let headers_vec: Vec<(&str, &str)> = request
            .headers()
            .iter()
            .map(|(name, value)| (name.as_str(), value.to_str().unwrap_or_default()))
            .collect();
        let request_url = request.url().to_string();
        let signable_request = SignableRequest::new(
            request.method().as_str(),
            &request_url,
            headers_vec.into_iter(),
            SignableBody::Bytes(&body_bytes),
        )
        .map_err(|err| BedrockError::Signer(format!("failed to create signable request: {err}")))?;

        let (signing_instructions, _signature) = sign(signable_request, &signing_params.into())
            .map_err(|err| BedrockError::Signer(format!("signing failed: {err}")))?
            .into_parts();

        for (name, value) in signing_instructions.headers() {
            let header_name =
                reqwest::header::HeaderName::from_bytes(name.as_bytes()).map_err(|err| {
                    BedrockError::Signer(format!("invalid signed header name {name:?}: {err}"))
                })?;
            let header_value = HeaderValue::from_str(value).map_err(|err| {
                BedrockError::Signer(format!("invalid signed header value for {name:?}: {err}"))
            })?;
            request.headers_mut().insert(header_name, header_value);
        }

        if !signing_instructions.params().is_empty() {
            let mut query = request.url_mut().query_pairs_mut();
            for (name, value) in signing_instructions.params() {
                query.append_pair(name, value);
            }
        }

        if !body_bytes.is_empty() {
            request.headers_mut().insert(
                reqwest::header::CONTENT_LENGTH,
                HeaderValue::from_str(&body_bytes.len().to_string())?,
            );
        }

        Ok(())
    }
}

#[cfg(feature = "aws")]
fn request_body_bytes(request: &reqwest::Request) -> BedrockResult<Vec<u8>> {
    let Some(body) = request.body() else {
        return Ok(Vec::new());
    };
    let Some(bytes) = body.as_bytes() else {
        return Err(BedrockError::InvalidBody(
            "request body is not a reusable byte buffer",
        ));
    };
    Ok(bytes.to_vec())
}
