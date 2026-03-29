#![allow(dead_code)]

use std::pin::Pin;
use std::sync::Arc;

use anthropic_sdk::integrations::vertex;
use serde_json::json;

struct StaticToken;

impl vertex::TokenProvider for StaticToken {
    fn token<'a>(
        &'a self,
    ) -> Pin<Box<dyn std::future::Future<Output = vertex::VertexResult<String>> + Send + 'a>> {
        Box::pin(async { Ok("token-123".to_string()) })
    }
}

#[tokio::test]
async fn vertex_rewrites_and_injects_token() {
    let middleware =
        vertex::VertexMiddleware::new("us-east5", "test-project", Arc::new(StaticToken));
    let request = vertex::VertexRequest::new(
        "https://aiplatform.googleapis.com",
        json!({
            "model": "claude-3-7-sonnet@20250219",
            "messages": [{"role": "user", "content": "hi"}],
        }),
    );

    let result = middleware
        .apply(request)
        .await
        .expect("middleware should succeed");
    assert!(result
        .url
        .contains("projects/test-project/locations/us-east5"));
    assert_eq!(
        result.headers.get("authorization").map(String::as_str),
        Some("Bearer token-123")
    );
    assert!(result.body.get("model").is_none());
}

#[tokio::test]
async fn vertex_uses_streaming_operation_when_stream_is_true() {
    let middleware =
        vertex::VertexMiddleware::new("us-east5", "test-project", Arc::new(StaticToken));
    let request = vertex::VertexRequest::new(
        "https://aiplatform.googleapis.com",
        json!({
            "model": "claude-3-7-sonnet@20250219",
            "stream": true,
            "messages": [{"role": "user", "content": "hi"}],
        }),
    );

    let result = middleware
        .apply(request)
        .await
        .expect("middleware should succeed");

    assert!(result.url.ends_with(":streamRawPredict"));
    assert!(result.body.get("model").is_none());
    assert_eq!(
        result.body.get("anthropic_version"),
        Some(&json!("vertex-2023-10-16"))
    );
}

struct FailingToken;

impl vertex::TokenProvider for FailingToken {
    fn token<'a>(
        &'a self,
    ) -> Pin<Box<dyn std::future::Future<Output = vertex::VertexResult<String>> + Send + 'a>> {
        Box::pin(async { Err(vertex::VertexError::Token("token unavailable".to_string())) })
    }
}

#[tokio::test]
async fn vertex_surfaces_token_provider_errors() {
    let middleware =
        vertex::VertexMiddleware::new("us-east5", "test-project", Arc::new(FailingToken));
    let request = vertex::VertexRequest::new(
        "https://aiplatform.googleapis.com",
        json!({
            "model": "claude-3-7-sonnet@20250219",
            "messages": [{"role": "user", "content": "hi"}],
        }),
    );

    let err = middleware
        .apply(request)
        .await
        .expect_err("token failure expected");
    assert!(matches!(err, vertex::VertexError::Token(_)));
}
