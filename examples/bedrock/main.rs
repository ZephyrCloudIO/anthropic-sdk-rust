use anthropic_sdk::integrations::bedrock::{
    BedrockMiddleware, BedrockRequest, BedrockResult, BedrockSigner,
};
use serde_json::json;
use std::sync::Arc;

struct DemoSigner;

impl BedrockSigner for DemoSigner {
    fn sign(&self, request: &mut BedrockRequest) -> BedrockResult<()> {
        request.headers.insert(
            "authorization".to_string(),
            "AWS4-HMAC-SHA256 demo-signature".to_string(),
        );
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let middleware = BedrockMiddleware::new("us-east-1").with_signer(Arc::new(DemoSigner));

    let request = BedrockRequest::new(
        "https://bedrock-runtime.us-east-1.amazonaws.com",
        json!({
            "model": "anthropic.claude-3-7-sonnet-20250219-v1:0",
            "max_tokens": 128,
            "messages": [{
                "role": "user",
                "content": [{"type": "text", "text": "Hello from Bedrock"}]
            }]
        }),
    );

    let rewritten = middleware.apply(request)?;
    println!("url: {}", rewritten.url);
    println!("headers: {:?}", rewritten.headers);
    println!("body: {}", serde_json::to_string_pretty(&rewritten.body)?);

    Ok(())
}
