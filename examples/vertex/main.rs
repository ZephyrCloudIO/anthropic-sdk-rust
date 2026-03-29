use anthropic_sdk::integrations::vertex::{
    TokenProvider, VertexError, VertexMiddleware, VertexRequest, VertexResult,
};
use serde_json::json;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

struct EnvTokenProvider;

impl TokenProvider for EnvTokenProvider {
    fn token<'a>(&'a self) -> Pin<Box<dyn Future<Output = VertexResult<String>> + Send + 'a>> {
        Box::pin(async {
            match std::env::var("VERTEX_BEARER_TOKEN") {
                Ok(token) if !token.trim().is_empty() => Ok(token),
                _ => Err(VertexError::Token(
                    "set VERTEX_BEARER_TOKEN before running this example".to_string(),
                )),
            }
        })
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let has_token = std::env::var("VERTEX_BEARER_TOKEN")
        .ok()
        .map(|v| !v.trim().is_empty())
        .unwrap_or(false);
    if !has_token {
        println!("Set VERTEX_BEARER_TOKEN to run this example.");
        return Ok(());
    }

    let project_id = std::env::var("VERTEX_PROJECT_ID")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| "my-gcp-project".to_string());
    let region = std::env::var("VERTEX_REGION")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| "us-east5".to_string());

    let middleware = VertexMiddleware::new(region, project_id, Arc::new(EnvTokenProvider));
    let request = VertexRequest::new(
        "https://aiplatform.googleapis.com",
        json!({
            "model": "claude-3-7-sonnet@20250219",
            "max_tokens": 128,
            "messages": [{
                "role": "user",
                "content": [{"type": "text", "text": "Hello from Vertex"}]
            }]
        }),
    );

    let rewritten = middleware.apply(request).await?;
    println!("url: {}", rewritten.url);
    println!("headers: {:?}", rewritten.headers);
    println!("body: {}", serde_json::to_string_pretty(&rewritten.body)?);

    Ok(())
}
