use std::time::Duration;

use anthropic_sdk::types::beta::{
    BetaFeature, BetaMessageCountTokensRequest, BetaMessageRequest, BetaMessageTokensCount,
    BetaRequestSpeed, BetaTypedOrRaw,
};
use anthropic_sdk::types::message::{
    ContentBlock, MessageCountTokensRequest, MessageInput, MessageRequest, Role,
};
use anthropic_sdk::Client;
use serde_json::{json, Value};
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

async fn setup_json_server() -> MockServer {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
        .mount(&server)
        .await;
    server
}

fn build_client(server: &MockServer) -> Client {
    Client::builder()
        .api_key("test-key")
        .base_url(server.uri())
        .max_retries(0)
        .timeout(Duration::from_secs(5))
        .build()
}

fn assert_beta_query(request: &Request) {
    let values = request
        .url
        .query_pairs()
        .filter(|(key, _)| key == "beta")
        .map(|(_, value)| value.to_string())
        .collect::<Vec<_>>();
    assert_eq!(values, vec!["true"]);
}

fn header_values(request: &Request, name: &str) -> Vec<String> {
    request
        .headers
        .get_all(name)
        .iter()
        .map(|value| {
            value
                .to_str()
                .expect("header value should be valid utf8")
                .to_string()
        })
        .collect()
}

#[tokio::test]
async fn beta_messages_create_uses_post_path_beta_query_and_explicit_beta_header() {
    let server = setup_json_server().await;
    let client = build_client(&server);

    let params = json!({
        "model": "claude-3-7-sonnet",
        "max_tokens": 32,
        "messages": [{"role": "user", "content": "hi"}]
    });
    let betas = ["feature-a"];

    let _: Value = client
        .beta
        .messages
        .create(&params, &betas)
        .await
        .expect("beta message create should succeed");

    let requests = server
        .received_requests()
        .await
        .expect("wiremock should capture requests");
    assert_eq!(requests.len(), 1);
    let request = &requests[0];

    assert_eq!(request.method.as_str(), "POST");
    assert_eq!(request.url.path(), "/v1/messages");
    assert_beta_query(request);
    assert_eq!(header_values(request, "anthropic-beta"), vec!["feature-a"]);
}

#[tokio::test]
async fn beta_messages_streaming_sets_accept_and_stream_flag() {
    let server = setup_json_server().await;
    let client = build_client(&server);

    let params = json!({
        "model": "claude-3-7-sonnet",
        "max_tokens": 32,
        "messages": [{"role": "user", "content": "hi"}]
    });
    let no_betas: [&str; 0] = [];

    client
        .beta
        .messages
        .create_streaming(&params, &no_betas)
        .await
        .expect("beta streaming request should succeed");

    let requests = server
        .received_requests()
        .await
        .expect("wiremock should capture requests");
    assert_eq!(requests.len(), 1);
    let request = &requests[0];

    assert_eq!(request.method.as_str(), "POST");
    assert_eq!(request.url.path(), "/v1/messages");
    assert_beta_query(request);
    assert_eq!(
        request.headers.get("accept").and_then(|v| v.to_str().ok()),
        Some("text/event-stream")
    );
    assert!(header_values(request, "anthropic-beta").is_empty());

    let payload: Value =
        serde_json::from_slice(&request.body).expect("request body should be json");
    assert_eq!(payload.get("stream"), Some(&Value::Bool(true)));
}

#[tokio::test]
async fn beta_messages_count_tokens_uses_post_count_tokens_path() {
    let server = setup_json_server().await;
    let client = build_client(&server);

    let params = json!({
        "model": "claude-3-7-sonnet",
        "messages": [{"role": "user", "content": "count me"}]
    });
    let betas = ["feature-a", "feature-b"];

    let _: Value = client
        .beta
        .messages
        .count_tokens(&params, &betas)
        .await
        .expect("beta count_tokens should succeed");

    let requests = server
        .received_requests()
        .await
        .expect("wiremock should capture requests");
    assert_eq!(requests.len(), 1);
    let request = &requests[0];

    assert_eq!(request.method.as_str(), "POST");
    assert_eq!(request.url.path(), "/v1/messages/count_tokens");
    assert_beta_query(request);
    assert_eq!(
        header_values(request, "anthropic-beta"),
        vec!["feature-a", "feature-b"]
    );
}

#[tokio::test]
async fn beta_messages_create_typed_contract_uses_beta_request_and_response_shapes() {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "msg_beta_typed",
            "type": "message",
            "role": "assistant",
            "content": [{"type": "text", "text": "hi"}],
            "model": "claude-3-7-sonnet",
            "stop_reason": "end_turn",
            "usage": {"input_tokens": 4, "output_tokens": 2},
            "container": {"id": "container_123"},
            "context_management": {"cleared": false}
        })))
        .mount(&server)
        .await;

    let client = build_client(&server);

    let params = BetaMessageRequest {
        betas: vec![BetaFeature::ComputerUse],
        params: MessageRequest {
            model: "claude-3-7-sonnet".into(),
            max_tokens: 32,
            messages: vec![MessageInput {
                role: Role::User,
                content: vec![ContentBlock::Text {
                    text: "hi".to_owned(),
                    citations: vec![],
                    cache_control: None,
                }],
            }],
            ..Default::default()
        },
        speed: Some(BetaRequestSpeed::Fast),
        context_management: Some(BetaTypedOrRaw::Raw(json!({"clear_tool_results": false}))),
        mcp_servers: vec![BetaTypedOrRaw::Raw(
            json!({"name": "server-a", "url": "https://mcp.example"}),
        )],
        output_format: Some(BetaTypedOrRaw::Raw(json!({"type": "json_schema"}))),
    };
    let betas = ["feature-a"];

    let response = client
        .beta
        .messages
        .create_typed(&params, &betas)
        .await
        .expect("beta message create_typed should succeed");

    assert_eq!(response.message.id, "msg_beta_typed");
    assert_eq!(response.message.usage.input_tokens, Some(4));
    assert!(matches!(
        response.container.as_ref(),
        Some(BetaTypedOrRaw::Typed(container)) if container.id == "container_123"
    ));
    assert!(matches!(
        response.context_management.as_ref(),
        Some(BetaTypedOrRaw::Typed(context))
            if context.applied_edits.is_empty()
                && context.extra.get("cleared") == Some(&json!(false))
    ));

    let requests = server
        .received_requests()
        .await
        .expect("wiremock should capture requests");
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(request.method.as_str(), "POST");
    assert_eq!(request.url.path(), "/v1/messages");
    assert_beta_query(request);
    assert_eq!(header_values(request, "anthropic-beta"), vec!["feature-a"]);

    let payload: Value =
        serde_json::from_slice(&request.body).expect("request body should be valid json");
    assert_eq!(payload["model"], "claude-3-7-sonnet");
    assert_eq!(payload["max_tokens"], 32);
    assert_eq!(payload["speed"], "fast");
    assert_eq!(
        payload["context_management"],
        json!({"clear_tool_results": false})
    );
    assert_eq!(
        payload["mcp_servers"],
        json!([{"name": "server-a", "url": "https://mcp.example"}])
    );
    assert_eq!(payload["output_format"], json!({"type": "json_schema"}));
    assert!(payload.get("betas").is_none());
    assert!(payload.get("params").is_none());
}

#[tokio::test]
async fn beta_messages_streaming_typed_sets_sse_accept_and_forces_stream_true() {
    let server = setup_json_server().await;
    let client = build_client(&server);

    let params = BetaMessageRequest {
        params: MessageRequest {
            model: "claude-3-7-sonnet".into(),
            max_tokens: 32,
            messages: vec![MessageInput {
                role: Role::User,
                content: vec![ContentBlock::Text {
                    text: "stream me".to_owned(),
                    citations: vec![],
                    cache_control: None,
                }],
            }],
            stream: Some(false),
            ..Default::default()
        },
        ..Default::default()
    };
    let betas = ["feature-stream"];

    client
        .beta
        .messages
        .create_streaming_typed(&params, &betas)
        .await
        .expect("beta streaming typed request should succeed");

    let requests = server
        .received_requests()
        .await
        .expect("wiremock should capture requests");
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(request.method.as_str(), "POST");
    assert_eq!(request.url.path(), "/v1/messages");
    assert_beta_query(request);
    assert_eq!(
        request.headers.get("accept").and_then(|v| v.to_str().ok()),
        Some("text/event-stream")
    );
    assert_eq!(
        header_values(request, "anthropic-beta"),
        vec!["feature-stream"]
    );

    let payload: Value =
        serde_json::from_slice(&request.body).expect("request body should be valid json");
    assert_eq!(payload["stream"], Value::Bool(true));
    assert!(payload.get("betas").is_none());
    assert!(payload.get("params").is_none());
}

#[tokio::test]
async fn beta_messages_count_tokens_typed_contract_supports_context_management_shape() {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "input_tokens": 19,
            "context_management": {"strategy": "retain"}
        })))
        .mount(&server)
        .await;

    let client = build_client(&server);

    let params = BetaMessageCountTokensRequest {
        betas: vec![BetaFeature::PromptCaching],
        params: MessageCountTokensRequest {
            model: "claude-3-7-sonnet".into(),
            messages: vec![MessageInput {
                role: Role::User,
                content: vec![ContentBlock::Text {
                    text: "count me".to_owned(),
                    citations: vec![],
                    cache_control: None,
                }],
            }],
            ..Default::default()
        },
        speed: Some(BetaRequestSpeed::Standard),
        context_management: Some(BetaTypedOrRaw::Raw(
            json!({"retain_function_results": true}),
        )),
        mcp_servers: vec![BetaTypedOrRaw::Raw(json!({"name": "server-b"}))],
        output_format: Some(BetaTypedOrRaw::Raw(json!({"schema": {"type": "object"}}))),
    };
    let betas = ["feature-a", "feature-b"];

    let response = client
        .beta
        .messages
        .count_tokens_typed(&params, &betas)
        .await
        .expect("beta count_tokens_typed should succeed");

    assert_eq!(
        response,
        BetaMessageTokensCount {
            input_tokens: 19,
            context_management: Some(BetaTypedOrRaw::Raw(json!({"strategy": "retain"}))),
        }
    );

    let requests = server
        .received_requests()
        .await
        .expect("wiremock should capture requests");
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(request.method.as_str(), "POST");
    assert_eq!(request.url.path(), "/v1/messages/count_tokens");
    assert_beta_query(request);
    assert_eq!(
        header_values(request, "anthropic-beta"),
        vec!["feature-a", "feature-b"]
    );

    let payload: Value =
        serde_json::from_slice(&request.body).expect("request body should be valid json");
    assert_eq!(payload["model"], "claude-3-7-sonnet");
    assert_eq!(payload["speed"], "standard");
    assert_eq!(
        payload["context_management"],
        json!({"retain_function_results": true})
    );
    assert_eq!(payload["mcp_servers"], json!([{"name": "server-b"}]));
    assert_eq!(
        payload["output_format"],
        json!({"schema": {"type": "object"}})
    );
    assert!(payload.get("max_tokens").is_none());
    assert!(payload.get("betas").is_none());
    assert!(payload.get("params").is_none());
}
