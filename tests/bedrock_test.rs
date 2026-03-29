#![allow(dead_code)]

use std::sync::Arc;

use anthropic_sdk::integrations::bedrock;
use serde_json::json;

#[test]
fn bedrock_url_and_body_are_rewritten() {
    let mut body = json!({
        "model": "anthropic.claude-3-sonnet-20240229-v1:0",
        "stream": true,
        "messages": [{"role": "user", "content": "hello"}],
    });

    let (model, stream) = bedrock::extract_model_and_stream(&body).expect("model should parse");
    assert!(stream);
    assert_eq!(
        bedrock::rewrite_bedrock_url("https://bedrock-runtime.us-east-1.amazonaws.com", &model, stream),
        "https://bedrock-runtime.us-east-1.amazonaws.com/model/anthropic.claude-3-sonnet-20240229-v1:0/invoke-with-response-stream"
    );

    bedrock::rewrite_bedrock_body(&mut body).expect("body should rewrite");
    assert!(body.get("model").is_none());
    assert!(body.get("stream").is_none());
    assert_eq!(
        body.get("anthropic_version"),
        Some(&json!("bedrock-2023-05-31"))
    );
}

#[test]
fn bedrock_url_rewrite_percent_encodes_model_segment() {
    let model = "arn:aws:bedrock:us-east-1:947123456126:application-inference-profile/xv9example4b";
    let rewritten = bedrock::rewrite_bedrock_url(
        "https://bedrock-runtime.us-east-1.amazonaws.com",
        model,
        false,
    );

    assert!(rewritten.ends_with("/invoke"));
    assert!(rewritten.contains("application-inference-profile%2Fxv9example4b"));
}

struct HeaderSigner;

impl bedrock::BedrockSigner for HeaderSigner {
    fn sign(&self, request: &mut bedrock::BedrockRequest) -> bedrock::BedrockResult<()> {
        request.headers.insert(
            "authorization".to_string(),
            "AWS4-HMAC-SHA256 test-signature".to_string(),
        );
        request
            .headers
            .insert("x-bedrock-signed".to_string(), "1".to_string());
        Ok(())
    }
}

#[test]
fn bedrock_apply_routes_beta_header_through_body_and_signer() {
    let middleware =
        bedrock::BedrockMiddleware::new("us-east-1").with_signer(Arc::new(HeaderSigner));
    let mut request = bedrock::BedrockRequest::new(
        "https://bedrock-runtime.us-east-1.amazonaws.com",
        json!({
            "model": "claude-3-sonnet",
            "messages": [{"role": "user", "content": "hello"}],
            "stream": false,
        }),
    );
    request
        .headers
        .insert("anthropic-beta".to_string(), "beta-a, beta-b".to_string());

    let rewritten = middleware
        .apply(request)
        .expect("bedrock apply should succeed");
    assert!(rewritten.url.ends_with("/model/claude-3-sonnet/invoke"));
    assert!(!rewritten.headers.contains_key("anthropic-beta"));
    assert_eq!(
        rewritten.headers.get("authorization").map(String::as_str),
        Some("AWS4-HMAC-SHA256 test-signature")
    );
    assert_eq!(
        rewritten
            .headers
            .get("x-bedrock-signed")
            .map(String::as_str),
        Some("1")
    );
    assert_eq!(
        rewritten.body.get("anthropic_beta"),
        Some(&json!(["beta-a", "beta-b"]))
    );
}
