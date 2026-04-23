use anthropic_sdk::types::message::{
    CacheControl, CacheControlTtl, ContentBlock, JsonOutputFormat, MessageCountTokensRequest,
    MessageInput, MessageRequest, MessageServiceTier, OutputConfig, OutputConfigEffort, Role,
    SystemPrompt, ThinkingConfig, ThinkingDisplay, Tool, ToolChoice,
};
use anthropic_sdk::Client;
use serde_json::{json, Value};
use wiremock::matchers::{body_json, header, method, path, query_param_is_missing};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn messages_create_contract_non_beta() {
    let server = MockServer::start().await;

    let request_body = json!({
        "model": "claude-3-7-sonnet-20250219",
        "max_tokens": 32,
        "messages": [{"role": "user", "content": "Hello"}],
    });

    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .and(query_param_is_missing("beta"))
        .and(header("anthropic-version", "2023-06-01"))
        .and(header("x-api-key", "sk-test"))
        .and(header("accept", "application/json"))
        .and(body_json(&request_body))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": "msg_123"})))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .api_key("sk-test")
        .build();

    let response: Value = client
        .messages
        .create(&request_body)
        .await
        .expect("messages.create should succeed");

    assert_eq!(response["id"], "msg_123");
}

#[tokio::test]
async fn messages_count_tokens_contract_non_beta() {
    let server = MockServer::start().await;

    let request_body = json!({
        "model": "claude-3-7-sonnet-20250219",
        "messages": [{"role": "user", "content": "Count me"}],
    });

    Mock::given(method("POST"))
        .and(path("/v1/messages/count_tokens"))
        .and(query_param_is_missing("beta"))
        .and(header("anthropic-version", "2023-06-01"))
        .and(header("x-api-key", "sk-test"))
        .and(header("accept", "application/json"))
        .and(body_json(&request_body))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"input_tokens": 7})))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .api_key("sk-test")
        .build();

    let response: Value = client
        .messages
        .count_tokens(&request_body)
        .await
        .expect("messages.count_tokens should succeed");

    assert_eq!(response["input_tokens"], 7);
}

#[tokio::test]
async fn messages_create_streaming_sets_sse_accept_and_stream_true() {
    let server = MockServer::start().await;

    let request_body = json!({
        "model": "claude-3-7-sonnet-20250219",
        "messages": [{"role": "user", "content": "Stream this"}],
        "stream": false,
    });

    let expected_body = json!({
        "model": "claude-3-7-sonnet-20250219",
        "messages": [{"role": "user", "content": "Stream this"}],
        "stream": true,
    });

    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .and(query_param_is_missing("beta"))
        .and(header("anthropic-version", "2023-06-01"))
        .and(header("x-api-key", "sk-test"))
        .and(header("accept", "text/event-stream"))
        .and(body_json(&expected_body))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_string("event: message_start\ndata: {\"type\":\"message_start\"}\n\n"),
        )
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .api_key("sk-test")
        .build();

    let response = client
        .messages
        .create_streaming(&request_body)
        .await
        .expect("messages.create_streaming should succeed");

    assert!(response.status().is_success());
}

#[tokio::test]
async fn messages_create_typed_contract_matches_extended_go_optional_fields() {
    let server = MockServer::start().await;

    let request_body = json!({
        "model": "claude-3-7-sonnet-20250219",
        "max_tokens": 128,
        "messages": [{
            "role": "user",
            "content": "Hello from typed request"
        }],
        "container": "container-123",
        "inference_geo": "us",
        "system": [{
            "type": "text",
            "text": "Today's date is 2024-06-01.",
            "cache_control": {
                "type": "ephemeral",
                "ttl": "5m"
            }
        }],
        "cache_control": {
            "type": "ephemeral",
            "ttl": "5m"
        },
        "output_config": {
            "effort": "low",
            "format": {
                "type": "json_schema",
                "schema": {
                    "foo": "bar"
                }
            }
        },
        "service_tier": "auto",
        "thinking": {
            "type": "adaptive",
            "display": "summarized"
        },
        "tool_choice": {
            "type": "auto",
            "disable_parallel_tool_use": true
        },
        "tools": [{
            "name": "get_weather",
            "description": "Get weather for a location",
            "input_schema": {
                "type": "object",
                "properties": {
                    "location": {"type": "string"}
                },
                "required": ["location"]
            },
            "type": "custom",
            "allowed_callers": ["direct"],
            "defer_loading": true,
            "eager_input_streaming": true,
            "strict": true,
            "input_examples": [{
                "location": "New York"
            }],
            "cache_control": {
                "type": "ephemeral",
                "ttl": "1h"
            }
        }],
        "stop_sequences": ["END"]
    });

    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .and(query_param_is_missing("beta"))
        .and(header("anthropic-version", "2023-06-01"))
        .and(header("x-api-key", "sk-test"))
        .and(header("accept", "application/json"))
        .and(body_json(&request_body))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "msg_typed",
            "type": "message",
            "role": "assistant",
            "content": [{"type": "text", "text": "Hi"}],
            "model": "claude-3-7-sonnet-20250219",
            "usage": {"input_tokens": 12, "output_tokens": 3}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .api_key("sk-test")
        .build();

    let params = MessageRequest {
        model: "claude-3-7-sonnet-20250219".into(),
        max_tokens: 128,
        messages: vec![MessageInput {
            role: Role::User,
            content: vec![ContentBlock::Text {
                text: "Hello from typed request".to_owned(),
                citations: vec![],
                cache_control: None,
            }],
        }],
        container: Some(serde_json::Value::String("container-123".to_owned())),
        inference_geo: Some("us".to_owned()),
        system: Some(SystemPrompt::Blocks(vec![ContentBlock::Text {
            text: "Today's date is 2024-06-01.".to_owned(),
            citations: vec![],
            cache_control: Some(CacheControl {
                kind: "ephemeral".to_owned(),
                ttl: Some(CacheControlTtl::Ttl5m),
            }),
        }])),
        cache_control: Some(CacheControl {
            kind: "ephemeral".to_owned(),
            ttl: Some(CacheControlTtl::Ttl5m),
        }),
        output_config: Some(OutputConfig {
            effort: Some(OutputConfigEffort::Low),
            format: Some(JsonOutputFormat {
                schema: Some(json!({"foo": "bar"})),
                ..Default::default()
            }),
            task_budget: None,
        }),
        service_tier: Some(MessageServiceTier::Auto),
        thinking: Some(ThinkingConfig::Adaptive {
            display: Some(ThinkingDisplay::Summarized),
        }),
        tools: vec![Tool {
            name: "get_weather".to_owned(),
            description: Some("Get weather for a location".to_owned()),
            input_schema: json!({
                "type": "object",
                "properties": {"location": {"type": "string"}},
                "required": ["location"]
            }),
            eager_input_streaming: Some(true),
            defer_loading: Some(true),
            strict: Some(true),
            r#type: Some("custom".to_owned()),
            allowed_callers: vec!["direct".to_owned()],
            input_examples: vec![json!({"location": "New York"})],
            cache_control: Some(CacheControl {
                kind: "ephemeral".to_owned(),
                ttl: Some(CacheControlTtl::Ttl1h),
            }),
            ..Default::default()
        }],
        tool_choice: Some(ToolChoice::Auto {
            disable_parallel_tool_use: Some(true),
        }),
        stop_sequences: vec!["END".to_owned()],
        ..Default::default()
    };

    let response = client
        .messages
        .create_typed(&params)
        .await
        .expect("messages.create_typed should succeed");

    assert_eq!(response.id, "msg_typed");
    assert_eq!(response.usage.input_tokens, Some(12));
}

#[tokio::test]
async fn messages_count_tokens_typed_contract_supports_system_union_and_none_tool_choice() {
    let server = MockServer::start().await;

    let request_body = json!({
        "model": "claude-3-7-sonnet-20250219",
        "messages": [{
            "role": "user",
            "content": "Count me"
        }],
        "system": "Today's date is 2024-06-01.",
        "tool_choice": {
            "type": "none"
        }
    });

    Mock::given(method("POST"))
        .and(path("/v1/messages/count_tokens"))
        .and(query_param_is_missing("beta"))
        .and(header("anthropic-version", "2023-06-01"))
        .and(header("x-api-key", "sk-test"))
        .and(header("accept", "application/json"))
        .and(body_json(&request_body))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"input_tokens": 42})))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .api_key("sk-test")
        .build();

    let params = MessageCountTokensRequest {
        model: "claude-3-7-sonnet-20250219".into(),
        messages: vec![MessageInput {
            role: Role::User,
            content: vec![ContentBlock::Text {
                text: "Count me".to_owned(),
                citations: vec![],
                cache_control: None,
            }],
        }],
        system: Some(SystemPrompt::Text("Today's date is 2024-06-01.".to_owned())),
        tool_choice: Some(ToolChoice::None),
        ..Default::default()
    };

    let response = client
        .messages
        .count_tokens_typed(&params)
        .await
        .expect("messages.count_tokens_typed should succeed");

    assert_eq!(response.input_tokens, 42);
}

#[tokio::test]
async fn messages_create_streaming_typed_sets_sse_accept_and_forces_stream_true() {
    let server = MockServer::start().await;

    let expected_body = json!({
        "model": "claude-3-7-sonnet-20250219",
        "max_tokens": 32,
        "messages": [{"role": "user", "content": "Stream typed"}],
        "stream": true
    });

    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .and(query_param_is_missing("beta"))
        .and(header("anthropic-version", "2023-06-01"))
        .and(header("x-api-key", "sk-test"))
        .and(header("accept", "text/event-stream"))
        .and(body_json(&expected_body))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_string("event: message_start\ndata: {\"type\":\"message_start\"}\n\n"),
        )
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .api_key("sk-test")
        .build();

    let params = MessageRequest {
        model: "claude-3-7-sonnet-20250219".into(),
        max_tokens: 32,
        messages: vec![MessageInput {
            role: Role::User,
            content: vec![ContentBlock::Text {
                text: "Stream typed".to_owned(),
                citations: vec![],
                cache_control: None,
            }],
        }],
        stream: Some(false),
        ..Default::default()
    };

    let response = client
        .messages
        .create_streaming_typed(&params)
        .await
        .expect("messages.create_streaming_typed should succeed");

    assert!(response.status().is_success());
}
