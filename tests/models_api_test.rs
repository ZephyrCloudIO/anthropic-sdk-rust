use anthropic_sdk::pagination::page::ListParams;
use anthropic_sdk::Client;
use serde_json::{json, Value};
use wiremock::matchers::{header, method, path, query_param, query_param_is_missing};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn models_list_contract_non_beta() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/models"))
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
        .build();

    let response: Value = client
        .models
        .list()
        .await
        .expect("models.list should succeed");

    assert_eq!(response["data"], json!([]));
}

#[tokio::test]
async fn models_get_contract_non_beta() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/models/claude-3-7-sonnet-20250219"))
        .and(query_param_is_missing("beta"))
        .and(header("anthropic-version", "2023-06-01"))
        .and(header("x-api-key", "sk-test"))
        .and(header("accept", "application/json"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"id": "claude-3-7-sonnet-20250219"})),
        )
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .api_key("sk-test")
        .build();

    let response: Value = client
        .models
        .get("claude-3-7-sonnet-20250219")
        .await
        .expect("models.get should succeed");

    assert_eq!(response["id"], "claude-3-7-sonnet-20250219");
}

#[tokio::test]
async fn models_list_with_params_encodes_query_fields() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .and(query_param("limit", "7"))
        .and(query_param("before_id", "model_before"))
        .and(query_param("after_id", "model_after_via_cursor"))
        .and(query_param_is_missing("beta"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .api_key("sk-test")
        .build();

    let params = ListParams::new()
        .with_limit(7)
        .with_before_id("model_before")
        .with_cursor("model_after_via_cursor");

    let _: Value = client
        .models
        .list_with_params(&params)
        .await
        .expect("models.list_with_params should succeed");
}
