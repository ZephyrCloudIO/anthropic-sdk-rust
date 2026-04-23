use std::time::Duration;

use anthropic_sdk::client::ClientError;
use anthropic_sdk::types::beta::{
    BetaCursorListParams, BetaFeature, BetaManagedAgentsFileResourceParams,
    BetaManagedAgentsSendSessionEvents, BetaManagedAgentsSessionEventUnion,
    BetaManagedAgentsStreamSessionEventsUnion, BetaMemoryStoreMemoryParams,
    BetaMemoryStoreNewParams, BetaPageResponse, BetaUserProfile, BetaUserProfileParams,
};
use anthropic_sdk::types::message::{
    JsonOutputFormat, Message, MessageInput, MessageRequest, OutputConfig, Role, TokenTaskBudget,
};
use anthropic_sdk::types::model::Model;
use anthropic_sdk::types::shared::{RefusalStopDetails, RefusalStopDetailsCategory};
use anthropic_sdk::Client;
use futures::StreamExt;
use serde_json::{json, Value};
use wiremock::matchers::{body_json, header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn build_client(server: &MockServer) -> Client {
    Client::builder()
        .api_key("test-key")
        .base_url(server.uri())
        .max_retries(0)
        .timeout(Duration::from_secs(5))
        .build()
}

#[tokio::test]
async fn memory_stores_create_sets_managed_agents_beta_header() {
    let server = MockServer::start().await;
    let client = build_client(&server);
    let no_betas: [&str; 0] = [];

    Mock::given(method("POST"))
        .and(path("/v1/memory_stores"))
        .and(query_param("beta", "true"))
        .and(header("anthropic-beta", "managed-agents-2026-04-01"))
        .and(body_json(json!({"name": "project memory"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "memstore_123",
            "type": "memory_store",
            "name": "project memory"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let response = client
        .beta
        .memory_stores
        .create(
            &BetaMemoryStoreNewParams {
                name: "project memory".to_owned(),
                ..Default::default()
            },
            &no_betas,
        )
        .await
        .expect("memory store create should succeed");

    assert_eq!(response.id, "memstore_123");
    assert_eq!(response.kind.as_deref(), Some("memory_store"));
}

#[tokio::test]
async fn agents_list_encodes_cursor_query_params() {
    let server = MockServer::start().await;
    let client = build_client(&server);
    let no_betas: [&str; 0] = [];

    Mock::given(method("GET"))
        .and(path("/v1/agents"))
        .and(query_param("beta", "true"))
        .and(query_param("limit", "3"))
        .and(query_param("include_archived", "true"))
        .and(query_param("page", "cursor_123"))
        .and(header("anthropic-beta", "managed-agents-2026-04-01"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [],
            "has_more": false
        })))
        .expect(1)
        .mount(&server)
        .await;

    let params = BetaCursorListParams::new()
        .with_limit(3)
        .with_page("cursor_123")
        .include_archived(true);

    let _: Value = client
        .beta
        .agents
        .list_with_params(&params, &no_betas)
        .await
        .expect("agents list should succeed");
}

#[tokio::test]
async fn session_events_list_send_and_stream_have_typed_surfaces() {
    let server = MockServer::start().await;
    let client = build_client(&server);
    let no_betas: [&str; 0] = [];

    Mock::given(method("GET"))
        .and(path("/v1/sessions/session_123/events"))
        .and(query_param("beta", "true"))
        .and(query_param("limit", "1"))
        .and(header("anthropic-beta", "managed-agents-2026-04-01"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": "event_1",
                "type": "agent.message",
                "processed_at": "2026-04-23T12:00:00Z",
                "content": [{"type": "text", "text": "hello"}],
                "extra_field": "preserved"
            }],
            "has_more": false
        })))
        .expect(1)
        .mount(&server)
        .await;

    let page: BetaPageResponse<BetaManagedAgentsSessionEventUnion> = client
        .beta
        .sessions
        .events
        .list_typed(
            "session_123",
            &BetaCursorListParams::new().with_limit(1),
            &no_betas,
        )
        .await
        .expect("session events list should succeed");

    assert_eq!(page.data[0].id.as_deref(), Some("event_1"));
    assert_eq!(page.data[0].kind.as_deref(), Some("agent.message"));
    assert_eq!(
        page.data[0].content.as_ref().and_then(|value| value.get(0)),
        Some(&json!({"type": "text", "text": "hello"}))
    );
    assert_eq!(
        page.data[0].extra.get("extra_field"),
        Some(&json!("preserved"))
    );

    Mock::given(method("POST"))
        .and(path("/v1/sessions/session_123/events"))
        .and(query_param("beta", "true"))
        .and(header("anthropic-beta", "managed-agents-2026-04-01"))
        .and(body_json(json!({
            "events": [{
                "type": "user.interrupt"
            }]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": "event_2",
                "type": "user.interrupt",
                "processed_at": "2026-04-23T12:01:00Z"
            }]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let sent: BetaManagedAgentsSendSessionEvents = client
        .beta
        .sessions
        .events
        .send_typed(
            "session_123",
            &json!({"events": [{"type": "user.interrupt"}]}),
            &no_betas,
        )
        .await
        .expect("session events send should succeed");

    assert_eq!(sent.data[0].id.as_deref(), Some("event_2"));
    assert_eq!(sent.data[0].kind.as_deref(), Some("user.interrupt"));

    Mock::given(method("GET"))
        .and(path("/v1/sessions/session_123/events/stream"))
        .and(query_param("beta", "true"))
        .and(header("anthropic-beta", "managed-agents-2026-04-01"))
        .and(header("accept", "text/event-stream"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_string(
                    "event: session.status_running\n\
                     data: {\"id\":\"event_3\",\"type\":\"session.status_running\",\"processed_at\":\"2026-04-23T12:02:00Z\"}\n\n",
                ),
        )
        .expect(1)
        .mount(&server)
        .await;

    let mut stream = client
        .beta
        .sessions
        .events
        .stream_typed("session_123", &no_betas)
        .await
        .expect("session event stream should start");
    let event: BetaManagedAgentsStreamSessionEventsUnion = stream
        .next()
        .await
        .expect("stream should yield an event")
        .expect("event should deserialize");

    assert_eq!(event.id.as_deref(), Some("event_3"));
    assert_eq!(event.kind.as_deref(), Some("session.status_running"));
}

#[tokio::test]
async fn memory_store_memory_create_encodes_view_as_query_param() {
    let server = MockServer::start().await;
    let client = build_client(&server);
    let no_betas: [&str; 0] = [];

    Mock::given(method("POST"))
        .and(path("/v1/memory_stores/memstore_123/memories"))
        .and(query_param("beta", "true"))
        .and(query_param("view", "full"))
        .and(header("anthropic-beta", "managed-agents-2026-04-01"))
        .and(body_json(
            json!({"path": "/notes/todo.md", "content": "ship it"}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "mem_123",
            "type": "memory",
            "path": "/notes/todo.md",
            "content": "ship it"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let response = client
        .beta
        .memory_stores
        .memories
        .create(
            "memstore_123",
            &BetaMemoryStoreMemoryParams {
                path: "/notes/todo.md".to_owned(),
                content: Some("ship it".to_owned()),
                view: Some("full".to_owned()),
                ..Default::default()
            },
            &no_betas,
        )
        .await
        .expect("memory create should succeed");

    assert_eq!(response.id, "mem_123");
}

#[tokio::test]
async fn user_profiles_list_uses_user_profiles_beta_header() {
    let server = MockServer::start().await;
    let client = build_client(&server);
    let no_betas: [&str; 0] = [];

    Mock::given(method("GET"))
        .and(path("/v1/user_profiles"))
        .and(query_param("beta", "true"))
        .and(query_param("order", "asc"))
        .and(header("anthropic-beta", "user-profiles-2026-03-24"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id": "usrprof_123", "type": "user_profile", "external_id": "external"}],
            "has_more": false
        })))
        .expect(1)
        .mount(&server)
        .await;

    let params = BetaCursorListParams::new().with_order("asc");
    let page: BetaPageResponse<BetaUserProfile> = client
        .beta
        .user_profiles
        .list(&params, &no_betas)
        .await
        .expect("user profiles list should succeed");

    assert_eq!(page.data[0].external_id.as_deref(), Some("external"));
}

#[tokio::test]
async fn user_profiles_create_serializes_metadata() {
    let server = MockServer::start().await;
    let client = build_client(&server);
    let no_betas: [&str; 0] = [];

    Mock::given(method("POST"))
        .and(path("/v1/user_profiles"))
        .and(query_param("beta", "true"))
        .and(header("anthropic-beta", "user-profiles-2026-03-24"))
        .and(body_json(json!({"external_id": "external"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "usrprof_123",
            "type": "user_profile",
            "external_id": "external"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let response = client
        .beta
        .user_profiles
        .create(
            &BetaUserProfileParams {
                external_id: Some("external".to_owned()),
                ..Default::default()
            },
            &no_betas,
        )
        .await
        .expect("user profile create should succeed");

    assert_eq!(response.id, "usrprof_123");
}

#[tokio::test]
async fn session_resources_add_mounts_file_resource() {
    let server = MockServer::start().await;
    let client = build_client(&server);
    let no_betas: [&str; 0] = [];

    Mock::given(method("POST"))
        .and(path("/v1/sessions/sesn_123/resources"))
        .and(query_param("beta", "true"))
        .and(header("anthropic-beta", "managed-agents-2026-04-01"))
        .and(body_json(json!({
            "file_id": "file_123",
            "type": "file",
            "mount_path": "/uploads/receipt.pdf"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "resource_123",
            "type": "file",
            "file_id": "file_123",
            "mount_path": "/uploads/receipt.pdf"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let mut params = BetaManagedAgentsFileResourceParams::new("file_123");
    params.mount_path = Some("/uploads/receipt.pdf".to_owned());

    let response = client
        .beta
        .sessions
        .resources
        .add("sesn_123", &params, &no_betas)
        .await
        .expect("session resource add should succeed");

    assert_eq!(response.id, "resource_123");
    assert_eq!(response.kind, "file");
    assert_eq!(response.extra["file_id"], "file_123");
}

#[tokio::test]
async fn http_status_errors_parse_api_error_type_and_request_id() {
    let server = MockServer::start().await;
    let client = build_client(&server);

    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("request-id", "req_123")
                .set_body_json(json!({
                    "error": {
                        "type": "rate_limit_error",
                        "message": "too many requests"
                    }
                })),
        )
        .expect(1)
        .mount(&server)
        .await;

    let err = client
        .models
        .list::<Value>()
        .await
        .expect_err("models list should return an API error");

    match err {
        ClientError::Api(api_error) => {
            assert_eq!(api_error.status_code, 429);
            assert_eq!(api_error.kind(), "rate_limit_error");
            assert_eq!(api_error.request_id(), Some("req_123"));
            assert_eq!(api_error.message(), "too many requests");
        }
        other => panic!("expected ClientError::Api, got {other:?}"),
    }
}

#[test]
fn beta_feature_serializes_latest_go_beta_header_values() {
    assert_eq!(
        serde_json::to_value(BetaFeature::FastMode20260201).expect("serialize beta feature"),
        json!("fast-mode-2026-02-01")
    );
    assert_eq!(
        serde_json::to_value(BetaFeature::McpClient20251120).expect("serialize beta feature"),
        json!("mcp-client-2025-11-20")
    );

    let parsed: BetaFeature =
        serde_json::from_value(json!("advisor-tool-2026-03-01")).expect("parse beta feature");
    assert_eq!(parsed, BetaFeature::AdvisorTool20260301);

    let unknown: BetaFeature =
        serde_json::from_value(json!("future-beta-2099-01-01")).expect("parse unknown beta");
    assert_eq!(
        unknown,
        BetaFeature::Other("future-beta-2099-01-01".to_owned())
    );
}

#[test]
fn message_request_serializes_new_output_and_user_profile_fields() {
    let request = MessageRequest {
        model: Model::ClaudeOpus47,
        max_tokens: 1024,
        messages: vec![MessageInput {
            role: Role::User,
            content: vec![],
        }],
        user_profile_id: Some("usrprof_123".to_owned()),
        output_config: Some(OutputConfig {
            format: Some(JsonOutputFormat::new(json!({"type": "object"}))),
            task_budget: Some(TokenTaskBudget {
                total: 300_000,
                remaining: Some(250_000),
                kind: "tokens".to_owned(),
            }),
            ..Default::default()
        }),
        ..Default::default()
    };

    let payload = serde_json::to_value(request).expect("serialize message request");
    assert_eq!(payload["model"], "claude-opus-4-7");
    assert_eq!(payload["user_profile_id"], "usrprof_123");
    assert_eq!(payload["output_config"]["task_budget"]["total"], 300_000);
    assert_eq!(
        payload["output_config"]["format"],
        json!({"type": "json_schema", "schema": {"type": "object"}})
    );
}

#[test]
fn message_deserializes_stop_details_and_parses_structured_output() {
    let message: Message = serde_json::from_value(json!({
        "id": "msg_123",
        "type": "message",
        "role": "assistant",
        "content": [{"type": "text", "text": "{\"ok\":true}"}],
        "model": "claude-mythos-preview",
        "stop_reason": "refusal",
        "stop_details": {"category": "cyber", "message": "policy"},
        "usage": {"input_tokens": 1, "output_tokens": 2}
    }))
    .expect("deserialize message");

    assert_eq!(
        message.stop_details,
        Some(RefusalStopDetails {
            category: Some(RefusalStopDetailsCategory::Cyber),
            message: Some("policy".to_owned()),
            ..Default::default()
        })
    );

    let parsed: Value = message.parse_output().expect("parse structured output");
    assert_eq!(parsed, json!({"ok": true}));
}
