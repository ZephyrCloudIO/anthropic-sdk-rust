use anthropic_sdk::integrations::bedrock::{BedrockMiddleware, BedrockRequest};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let middleware = BedrockMiddleware::new("us-east-1");

    let request = BedrockRequest::new(
        "https://bedrock-runtime.us-east-1.amazonaws.com",
        json!({
            "model": "anthropic.claude-3-7-sonnet-20250219-v1:0",
            "stream": true,
            "max_tokens": 128,
            "messages": [{
                "role": "user",
                "content": [{"type": "text", "text": "Stream a short haiku."}]
            }]
        }),
    );

    let rewritten = middleware.apply(request)?;
    println!("streaming url: {}", rewritten.url);
    println!("body: {}", serde_json::to_string_pretty(&rewritten.body)?);

    Ok(())
}
