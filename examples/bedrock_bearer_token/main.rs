use anthropic_sdk::integrations::bedrock::{
    BedrockMiddleware, BedrockRequest, BedrockResult, BedrockSigner,
};
use serde_json::json;
use std::sync::Arc;

/// A signer that authenticates Bedrock requests using a bearer token
/// instead of SigV4 credentials.
struct BearerTokenSigner {
    token: String,
}

impl BearerTokenSigner {
    fn new(token: impl Into<String>) -> Self {
        Self {
            token: token.into(),
        }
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Read the bearer token from the environment variable or use a placeholder.
    let token =
        std::env::var("AWS_BEARER_TOKEN_BEDROCK").unwrap_or_else(|_| "my-bearer-token".to_string());

    let region = std::env::var("AWS_REGION").unwrap_or_else(|_| "us-east-1".to_string());

    let signer = Arc::new(BearerTokenSigner::new(&token));
    let middleware = BedrockMiddleware::new(&region).with_signer(signer);

    let content =
        "Write me a function to call the Anthropic message API in Node.js using the Anthropic Typescript SDK.";

    println!("[user]: {content}");

    let request = BedrockRequest::new(
        format!("https://bedrock-runtime.{region}.amazonaws.com"),
        json!({
            "model": "us.anthropic.claude-sonnet-4-20250514-v1:0",
            "max_tokens": 1024,
            "messages": [{
                "role": "user",
                "content": [{"type": "text", "text": content}]
            }],
            "stop_sequences": ["```\n"]
        }),
    );

    let rewritten = middleware.apply(request)?;
    println!("url: {}", rewritten.url);
    println!("headers: {:?}", rewritten.headers);
    println!("body: {}", serde_json::to_string_pretty(&rewritten.body)?);

    Ok(())
}
