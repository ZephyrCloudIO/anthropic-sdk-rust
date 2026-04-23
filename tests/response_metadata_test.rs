use anthropic_sdk::types::beta::BetaManagedAgentsAgent;
use anthropic_sdk::{Client, ResponseJson};
use serde_json::{json, Value};
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[test]
fn response_json_tracks_field_presence_and_raw_payload() {
    let tracked: ResponseJson<BetaManagedAgentsAgent> = serde_json::from_value(json!({
        "id": "agent_123",
        "type": "agent",
        "name": "support agent",
        "description": "Handles support tasks",
        "created_at": "2026-04-23T12:00:00Z",
        "updated_at": "2026-04-23T12:01:00Z",
        "version": 4,
        "metadata": {"team": "support"},
        "model": {"model": "claude-sonnet-4-5"},
        "extra_field": {"preserved": true}
    }))
    .expect("response metadata wrapper should deserialize");

    assert_eq!(tracked.id, "agent_123");
    assert_eq!(tracked.kind.as_deref(), Some("agent"));
    assert_eq!(tracked.version, Some(4));
    assert_eq!(tracked.metadata.get("team"), Some(&json!("support")));
    assert_eq!(
        tracked.extra.get("extra_field"),
        Some(&json!({"preserved": true}))
    );
    assert!(tracked.field("name").valid());
    assert_eq!(
        tracked.field("name").raw_json().as_deref(),
        Some("\"support agent\"")
    );
    assert!(tracked.field("metadata").valid());
    assert!(!tracked.field("missing").valid());
    assert!(tracked.raw_json().contains("\"agent_123\""));
}

#[tokio::test]
async fn generic_services_can_return_response_json_metadata() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/agents/agent_123"))
        .and(query_param("beta", "true"))
        .and(header("anthropic-beta", "managed-agents-2026-04-01"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "agent_123",
            "type": "agent",
            "name": "support agent",
            "version": 4,
            "metadata": {"team": "support"}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .api_key("test-key")
        .base_url(server.uri())
        .build();
    let no_betas: [&str; 0] = [];

    let response: ResponseJson<BetaManagedAgentsAgent> = client
        .beta
        .agents
        .get("agent_123", &no_betas)
        .await
        .expect("typed metadata response should deserialize");

    assert_eq!(response.value.id, "agent_123");
    assert_eq!(response.field("version").value(), Some(&Value::from(4)));
}
