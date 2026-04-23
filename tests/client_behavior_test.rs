use anthropic_sdk::pagination::page::ListParams;
use anthropic_sdk::{Client, RequestOptions};
use serde_json::{json, Value};
use wiremock::matchers::{header, method, path, query_param, query_param_is_missing};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn client_sends_both_api_key_and_authorization_when_configured() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .and(query_param_is_missing("beta"))
        .and(header("anthropic-version", "2023-06-01"))
        .and(header("x-api-key", "sk-test"))
        .and(header("authorization", "Bearer auth-token-123"))
        .and(header("accept", "application/json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .api_key("sk-test")
        .auth_token("auth-token-123")
        .build();

    let _: Value = client
        .models
        .list()
        .await
        .expect("models.list should succeed");
}

#[tokio::test]
async fn client_sends_authorization_without_api_key_when_only_auth_token_is_set() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .and(query_param_is_missing("beta"))
        .and(header("anthropic-version", "2023-06-01"))
        .and(header("authorization", "Bearer auth-token-456"))
        .and(header("accept", "application/json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .auth_token("auth-token-456")
        .build();

    let _: Value = client
        .models
        .list()
        .await
        .expect("models.list should succeed");

    let requests = server
        .received_requests()
        .await
        .expect("mock server should keep request history");

    assert_eq!(requests.len(), 1);
    assert!(requests[0].headers.get("authorization").is_some());
    assert!(requests[0].headers.get("x-api-key").is_none());
}

#[tokio::test]
async fn client_applies_default_query_and_does_not_add_beta_query_for_non_beta_routes() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .and(query_param("trace", "1"))
        .and(query_param_is_missing("beta"))
        .and(header("anthropic-version", "2023-06-01"))
        .and(header("x-api-key", "sk-test"))
        .and(header("accept", "application/json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .api_key("sk-test")
        .default_query("trace", "1")
        .build();

    let _: Value = client
        .models
        .list()
        .await
        .expect("models.list should succeed");
}

#[tokio::test]
async fn request_options_can_set_add_and_delete_query_parameters() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .api_key("sk-test")
        .default_query("trace", "default")
        .default_query("mode", "one")
        .build();

    let options = RequestOptions::new()
        .with_query("trace", "override")
        .with_query_add("trace", "second")
        .with_query_del("mode");

    let _: Value = client
        .models
        .list_with_options(options)
        .await
        .expect("models.list should succeed");

    let requests = server
        .received_requests()
        .await
        .expect("mock server should keep request history");

    let trace_values: Vec<String> = requests[0]
        .url
        .query_pairs()
        .filter_map(|(key, value)| (key == "trace").then(|| value.into_owned()))
        .collect();

    assert_eq!(trace_values, vec!["override", "second"]);
    assert!(requests[0].url.query_pairs().all(|(key, _)| key != "mode"));
}

#[tokio::test]
async fn request_options_can_override_service_generated_query_parameters() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .api_key("sk-test")
        .build();
    let params = ListParams::new()
        .with_limit(10)
        .with_after_id("cursor-from-params");
    let options = RequestOptions::new()
        .with_query("limit", "20")
        .with_query_add("limit", "30")
        .with_query_del("after_id");

    let _: Value = client
        .models
        .list_with_params_and_options(&params, options)
        .await
        .expect("models.list should succeed");

    let requests = server
        .received_requests()
        .await
        .expect("mock server should keep request history");

    let limit_values: Vec<String> = requests[0]
        .url
        .query_pairs()
        .filter_map(|(key, value)| (key == "limit").then(|| value.into_owned()))
        .collect();

    assert_eq!(limit_values, vec!["20", "30"]);
    assert!(requests[0]
        .url
        .query_pairs()
        .all(|(key, _)| key != "after_id"));
}

#[tokio::test]
async fn request_options_apply_nested_json_set_and_delete_overrides() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": "msg_123"})))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .api_key("sk-test")
        .build();
    let request_body = json!({
        "model": "claude-sonnet-4-5",
        "max_tokens": 1,
        "messages": [],
        "metadata": {
            "user_id": "old-user",
            "remove_me": true
        },
        "tools": [{
            "name": "old_tool",
            "description": "old",
            "input_schema": {
                "type": "object",
                "properties": {
                    "stale": {"type": "string"}
                }
            }
        }]
    });

    let options = RequestOptions::new()
        .with_json_set("metadata.user_id", json!("new-user"))
        .with_json_set("metadata.key\\.with\\.dots", json!("dotty"))
        .with_json_del("metadata.remove_me")
        .with_json_set("tools.0.name", json!("new_tool"))
        .with_json_set(
            "tools[0].input_schema.properties.location",
            json!({"type": "string"}),
        )
        .with_json_del("tools.0.input_schema.properties.stale");

    let _: Value = client
        .messages
        .create_with_options(&request_body, options)
        .await
        .expect("messages.create should succeed");

    let requests = server
        .received_requests()
        .await
        .expect("mock server should keep request history");
    let payload: Value =
        serde_json::from_slice(&requests[0].body).expect("request body should be valid JSON");

    assert_eq!(payload["metadata"]["user_id"], "new-user");
    assert_eq!(payload["metadata"]["key.with.dots"], "dotty");
    assert!(payload["metadata"].get("remove_me").is_none());
    assert_eq!(payload["tools"][0]["name"], "new_tool");
    assert_eq!(
        payload["tools"][0]["input_schema"]["properties"]["location"],
        json!({"type": "string"})
    );
    assert!(payload["tools"][0]["input_schema"]["properties"]
        .get("stale")
        .is_none());
}
