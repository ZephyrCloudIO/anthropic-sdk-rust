use anthropic_sdk::Client;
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
