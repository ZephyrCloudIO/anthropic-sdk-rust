use anthropic_sdk::pagination::page::ListParams;
use anthropic_sdk::Client;
use serde_json::{json, Value};
use wiremock::matchers::{body_json, header, method, path, query_param, query_param_is_missing};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn batches_create_contract_non_beta() {
    let server = MockServer::start().await;

    let request_body = json!({
        "requests": [{
            "custom_id": "item-1",
            "params": {
                "model": "claude-3-7-sonnet-20250219",
                "max_tokens": 32,
                "messages": [{"role": "user", "content": "Hello"}],
            }
        }]
    });

    Mock::given(method("POST"))
        .and(path("/v1/messages/batches"))
        .and(query_param_is_missing("beta"))
        .and(header("anthropic-version", "2023-06-01"))
        .and(header("x-api-key", "sk-test"))
        .and(header("accept", "application/json"))
        .and(body_json(&request_body))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": "batch_123"})))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .api_key("sk-test")
        .build();

    let response: Value = client
        .batches
        .create(&request_body)
        .await
        .expect("batches.create should succeed");

    assert_eq!(response["id"], "batch_123");
}

#[tokio::test]
async fn batches_methods_and_paths_contract_non_beta() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/messages/batches/batch_123"))
        .and(query_param_is_missing("beta"))
        .and(header("anthropic-version", "2023-06-01"))
        .and(header("x-api-key", "sk-test"))
        .and(header("accept", "application/json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": "batch_123"})))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v1/messages/batches"))
        .and(query_param_is_missing("beta"))
        .and(header("anthropic-version", "2023-06-01"))
        .and(header("x-api-key", "sk-test"))
        .and(header("accept", "application/json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("DELETE"))
        .and(path("/v1/messages/batches/batch_123"))
        .and(query_param_is_missing("beta"))
        .and(header("anthropic-version", "2023-06-01"))
        .and(header("x-api-key", "sk-test"))
        .and(header("accept", "application/json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": "batch_123"})))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path("/v1/messages/batches/batch_123/cancel"))
        .and(query_param_is_missing("beta"))
        .and(header("anthropic-version", "2023-06-01"))
        .and(header("x-api-key", "sk-test"))
        .and(header("accept", "application/json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": "batch_123"})))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .api_key("sk-test")
        .build();

    let _: Value = client
        .batches
        .get("batch_123")
        .await
        .expect("batches.get should succeed");

    let _: Value = client
        .batches
        .list()
        .await
        .expect("batches.list should succeed");

    let _: Value = client
        .batches
        .delete("batch_123")
        .await
        .expect("batches.delete should succeed");

    let _: Value = client
        .batches
        .cancel("batch_123")
        .await
        .expect("batches.cancel should succeed");
}

#[tokio::test]
async fn batches_results_streaming_uses_jsonl_accept_header() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/messages/batches/batch_123/results"))
        .and(query_param_is_missing("beta"))
        .and(header("anthropic-version", "2023-06-01"))
        .and(header("x-api-key", "sk-test"))
        .and(header("accept", "application/x-jsonl"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "application/x-jsonl")
                .set_body_string("{\"custom_id\":\"item-1\"}\n"),
        )
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .api_key("sk-test")
        .build();

    let response = client
        .batches
        .results_streaming("batch_123")
        .await
        .expect("batches.results_streaming should succeed");

    assert!(response.status().is_success());
}

#[tokio::test]
async fn batches_list_with_params_encodes_query_fields() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/messages/batches"))
        .and(query_param("limit", "5"))
        .and(query_param("before_id", "batch_before"))
        .and(query_param("after_id", "batch_after_via_token"))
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
        .with_limit(5)
        .with_before_id("batch_before")
        .with_token("batch_after_via_token");

    let _: Value = client
        .batches
        .list_with_params(&params)
        .await
        .expect("batches.list_with_params should succeed");
}
