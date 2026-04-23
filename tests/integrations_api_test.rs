use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use anthropic_sdk::integrations::bedrock::BedrockResult;
use anthropic_sdk::integrations::vertex::VertexResult;
use anthropic_sdk::integrations::{
    aws_gateway_base_url, bedrock_mantle_base_url, new_aws_gateway_client,
    new_bedrock_mantle_client, AwsGatewayConfig, BedrockMantleConfig,
};
use anthropic_sdk::integrations::{
    BedrockMiddleware, BedrockRequest, BedrockSigner, TokenProvider, VertexMiddleware,
};
use anthropic_sdk::{Client, RequestConfig};
use serde_json::{json, Value};
use wiremock::matchers::{body_json, header, method, path, query_param_is_missing};
use wiremock::{Mock, MockServer, ResponseTemplate};

struct TestBedrockSigner;

impl BedrockSigner for TestBedrockSigner {
    fn sign(&self, request: &mut BedrockRequest) -> BedrockResult<()> {
        request.headers.insert(
            "authorization".to_string(),
            "AWS4-HMAC-SHA256 integration-test".to_string(),
        );
        request
            .headers
            .insert("x-bedrock-signed".to_string(), "1".to_string());
        Ok(())
    }
}

struct StaticToken;

impl TokenProvider for StaticToken {
    fn token<'a>(&'a self) -> Pin<Box<dyn Future<Output = VertexResult<String>> + Send + 'a>> {
        Box::pin(async { Ok("vertex-token-123".to_string()) })
    }
}

#[tokio::test]
async fn aws_gateway_client_uses_api_key_and_workspace_headers() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .and(header("x-api-key", "aws-key-123"))
        .and(header("anthropic-workspace-id", "workspace-123"))
        .and(header("accept", "application/json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .expect(1)
        .mount(&server)
        .await;

    let client = new_aws_gateway_client(AwsGatewayConfig {
        api_key: Some("aws-key-123".to_string()),
        workspace_id: Some("workspace-123".to_string()),
        base_url: Some(server.uri()),
        ..AwsGatewayConfig::default()
    })
    .await
    .expect("AWS gateway client should build");

    let response: Value = client
        .models
        .list()
        .await
        .expect("models.list should succeed");
    assert_eq!(response["data"], json!([]));
}

#[tokio::test]
async fn bedrock_mantle_client_uses_bearer_auth() {
    let server = MockServer::start().await;
    let request_body = json!({
        "model": "claude-sonnet-4-5",
        "max_tokens": 16,
        "messages": [{"role": "user", "content": "Hello"}],
    });

    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .and(header("authorization", "Bearer mantle-token-123"))
        .and(header("accept", "application/json"))
        .and(body_json(&request_body))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": "msg_mantle"})))
        .expect(1)
        .mount(&server)
        .await;

    let client = new_bedrock_mantle_client(BedrockMantleConfig {
        api_key: Some("mantle-token-123".to_string()),
        base_url: Some(server.uri()),
        ..BedrockMantleConfig::default()
    })
    .await
    .expect("Bedrock Mantle client should build");

    let response: Value = client
        .messages
        .create(&request_body)
        .await
        .expect("messages.create should succeed");
    assert_eq!(response["id"], "msg_mantle");
}

#[test]
fn aws_integration_base_urls_match_go_helpers() {
    assert_eq!(
        aws_gateway_base_url("us-east-1"),
        "https://aws-external-anthropic.us-east-1.api.aws"
    );
    assert_eq!(
        bedrock_mantle_base_url("us-west-2"),
        "https://bedrock-mantle.us-west-2.api.aws/anthropic"
    );
}

#[cfg(feature = "aws")]
#[tokio::test]
async fn aws_gateway_client_can_sign_with_sigv4_credentials() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .expect(1)
        .mount(&server)
        .await;

    let client = new_aws_gateway_client(AwsGatewayConfig {
        aws_access_key: Some("test-access-key".to_string()),
        aws_secret_access_key: Some("test-secret-key".to_string()),
        aws_region: Some("us-east-1".to_string()),
        workspace_id: Some("workspace-sigv4".to_string()),
        base_url: Some(server.uri()),
        ..AwsGatewayConfig::default()
    })
    .await
    .expect("AWS gateway client should build");

    let _: Value = client
        .models
        .list()
        .await
        .expect("models.list should succeed");

    let requests = server
        .received_requests()
        .await
        .expect("wiremock should capture requests");
    let auth = requests[0]
        .headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .expect("SigV4 authorization header should be present");

    assert!(auth.starts_with("AWS4-HMAC-SHA256"));
    assert!(auth.contains("/aws-external-anthropic/"));
    assert!(requests[0].headers.get("x-api-key").is_none());
    assert_eq!(
        requests[0]
            .headers
            .get("anthropic-workspace-id")
            .and_then(|value| value.to_str().ok()),
        Some("workspace-sigv4")
    );
}

#[cfg(feature = "aws")]
#[tokio::test]
async fn bedrock_mantle_client_can_sign_with_sigv4_credentials() {
    let server = MockServer::start().await;
    let request_body = json!({
        "model": "claude-sonnet-4-5",
        "max_tokens": 16,
        "messages": [{"role": "user", "content": "Hello"}],
    });

    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .and(body_json(&request_body))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": "msg_mantle"})))
        .expect(1)
        .mount(&server)
        .await;

    let client = new_bedrock_mantle_client(BedrockMantleConfig {
        aws_access_key: Some("test-access-key".to_string()),
        aws_secret_access_key: Some("test-secret-key".to_string()),
        aws_region: Some("us-east-1".to_string()),
        base_url: Some(server.uri()),
        ..BedrockMantleConfig::default()
    })
    .await
    .expect("Bedrock Mantle client should build");

    let _: Value = client
        .messages
        .create(&request_body)
        .await
        .expect("messages.create should succeed");

    let requests = server
        .received_requests()
        .await
        .expect("wiremock should capture requests");
    let auth = requests[0]
        .headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .expect("SigV4 authorization header should be present");

    assert!(auth.starts_with("AWS4-HMAC-SHA256"));
    assert!(auth.contains("/bedrock-mantle/"));
    assert!(requests[0].headers.get("x-api-key").is_none());
}

#[tokio::test]
async fn bedrock_middleware_mutates_messages_requests_via_request_config_builder() {
    let server = MockServer::start().await;
    let request_body = json!({
        "model": "claude-3-sonnet",
        "max_tokens": 16,
        "messages": [{"role": "user", "content": "Hello"}],
    });
    let expected_body = json!({
        "max_tokens": 16,
        "messages": [{"role": "user", "content": "Hello"}],
        "anthropic_version": "bedrock-2023-05-31",
        "anthropic_beta": ["beta-feature-1"],
    });

    Mock::given(method("POST"))
        .and(path("/model/claude-3-sonnet/invoke"))
        .and(query_param_is_missing("beta"))
        .and(header("x-api-key", "sk-test"))
        .and(header("authorization", "AWS4-HMAC-SHA256 integration-test"))
        .and(header("x-bedrock-signed", "1"))
        .and(header("accept", "application/json"))
        .and(body_json(&expected_body))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": "msg_bedrock"})))
        .expect(1)
        .mount(&server)
        .await;

    let config = RequestConfig::builder()
        .base_url(server.uri())
        .api_key("sk-test")
        .default_header("anthropic-beta", "beta-feature-1")
        .expect("default header should be valid")
        .with_middleware(
            BedrockMiddleware::new("us-east-1").with_signer(Arc::new(TestBedrockSigner)),
        )
        .build();
    let client = Client::from_config(config);

    let response: Value = client
        .messages
        .create(&request_body)
        .await
        .expect("messages.create should succeed");
    assert_eq!(response["id"], "msg_bedrock");

    let requests = server
        .received_requests()
        .await
        .expect("wiremock should capture requests");
    assert_eq!(requests.len(), 1);
    assert!(requests[0].headers.get("anthropic-beta").is_none());
}

#[tokio::test]
async fn vertex_middleware_rewrites_streaming_messages_via_client_builder() {
    let server = MockServer::start().await;
    let request_body = json!({
        "model": "claude-3-7-sonnet@20250219",
        "stream": true,
        "messages": [{"role": "user", "content": "Hello"}],
    });
    let expected_body = json!({
        "stream": true,
        "messages": [{"role": "user", "content": "Hello"}],
        "anthropic_version": "vertex-2023-10-16",
    });

    Mock::given(method("POST"))
        .and(path(
            "/v1/projects/test-project/locations/us-east5/publishers/anthropic/models/claude-3-7-sonnet@20250219:streamRawPredict",
        ))
        .and(query_param_is_missing("beta"))
        .and(header("authorization", "Bearer vertex-token-123"))
        .and(header("accept", "text/event-stream"))
        .and(body_json(&expected_body))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_string("event: ping\ndata: {}\n\n"),
        )
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .with_middleware(VertexMiddleware::new(
            "us-east5",
            "test-project",
            Arc::new(StaticToken),
        ))
        .build();

    let response = client
        .messages
        .create_streaming(&request_body)
        .await
        .expect("messages.create_streaming should succeed");
    assert!(response.status().is_success());
}

#[tokio::test]
async fn vertex_middleware_rewrites_count_tokens_path() {
    let server = MockServer::start().await;
    let request_body = json!({
        "model": "claude-3-7-sonnet@20250219",
        "messages": [{"role": "user", "content": "Count this"}],
    });
    let expected_body = json!({
        "model": "claude-3-7-sonnet@20250219",
        "messages": [{"role": "user", "content": "Count this"}],
        "anthropic_version": "vertex-2023-10-16",
    });

    Mock::given(method("POST"))
        .and(path(
            "/v1/projects/test-project/locations/us-east5/publishers/anthropic/models/count-tokens:rawPredict",
        ))
        .and(query_param_is_missing("beta"))
        .and(header("authorization", "Bearer vertex-token-123"))
        .and(header("accept", "application/json"))
        .and(body_json(&expected_body))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"input_tokens": 7})))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .with_middleware(VertexMiddleware::new(
            "us-east5",
            "test-project",
            Arc::new(StaticToken),
        ))
        .build();

    let response: Value = client
        .messages
        .count_tokens(&request_body)
        .await
        .expect("messages.count_tokens should succeed");
    assert_eq!(response["input_tokens"], 7);
}
