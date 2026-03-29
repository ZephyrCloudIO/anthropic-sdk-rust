use std::time::Duration;

use anthropic_sdk::pagination::page::ListParams;
use anthropic_sdk::Client;
use serde_json::{json, Value};
use wiremock::matchers::{any, method, path, query_param, query_param_is_missing};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const DEFAULT_BATCHES_BETA: &str = "message-batches-2024-09-24";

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

fn assert_batch_default_beta_header(request: &Request, custom: &[&str]) {
    let values = header_values(request, "anthropic-beta");
    assert!(values.contains(&DEFAULT_BATCHES_BETA.to_string()));
    for value in custom {
        assert!(values.contains(&value.to_string()));
    }
    assert_eq!(values.len(), custom.len() + 1);
}

#[tokio::test]
async fn beta_batches_create_uses_post_path_query_and_default_header() {
    let server = setup_json_server().await;
    let client = build_client(&server);

    let params = json!({
        "requests": [{
            "custom_id": "req-1",
            "params": {
                "model": "claude-3-7-sonnet",
                "max_tokens": 16,
                "messages": [{"role": "user", "content": "hi"}]
            }
        }]
    });
    let betas = ["batch-feature"];

    let _: Value = client
        .beta
        .batches
        .create(&params, &betas)
        .await
        .expect("beta batch create should succeed");

    let requests = server
        .received_requests()
        .await
        .expect("wiremock should capture requests");
    assert_eq!(requests.len(), 1);
    let request = &requests[0];

    assert_eq!(request.method.as_str(), "POST");
    assert_eq!(request.url.path(), "/v1/messages/batches");
    assert_beta_query(request);
    assert_batch_default_beta_header(request, &betas);
}

#[tokio::test]
async fn beta_batches_get_list_delete_and_cancel_use_expected_methods_and_paths() {
    let server = setup_json_server().await;
    let client = build_client(&server);
    let no_betas: [&str; 0] = [];

    let _: Value = client
        .beta
        .batches
        .get("batch_123", &no_betas)
        .await
        .expect("beta batch get should succeed");
    let _: Value = client
        .beta
        .batches
        .list(&no_betas)
        .await
        .expect("beta batch list should succeed");
    let _: Value = client
        .beta
        .batches
        .delete("batch_123", &no_betas)
        .await
        .expect("beta batch delete should succeed");
    let _: Value = client
        .beta
        .batches
        .cancel("batch_123", &no_betas)
        .await
        .expect("beta batch cancel should succeed");

    let requests = server
        .received_requests()
        .await
        .expect("wiremock should capture requests");
    assert_eq!(requests.len(), 4);

    assert_eq!(requests[0].method.as_str(), "GET");
    assert_eq!(requests[0].url.path(), "/v1/messages/batches/batch_123");
    assert_beta_query(&requests[0]);
    assert_batch_default_beta_header(&requests[0], &[]);

    assert_eq!(requests[1].method.as_str(), "GET");
    assert_eq!(requests[1].url.path(), "/v1/messages/batches");
    assert_beta_query(&requests[1]);
    assert_batch_default_beta_header(&requests[1], &[]);

    assert_eq!(requests[2].method.as_str(), "DELETE");
    assert_eq!(requests[2].url.path(), "/v1/messages/batches/batch_123");
    assert_beta_query(&requests[2]);
    assert_batch_default_beta_header(&requests[2], &[]);

    assert_eq!(requests[3].method.as_str(), "POST");
    assert_eq!(
        requests[3].url.path(),
        "/v1/messages/batches/batch_123/cancel"
    );
    assert_beta_query(&requests[3]);
    assert_batch_default_beta_header(&requests[3], &[]);
}

#[tokio::test]
async fn beta_batches_results_streaming_sets_jsonl_accept_header() {
    let server = setup_json_server().await;
    let client = build_client(&server);
    let no_betas: [&str; 0] = [];

    client
        .beta
        .batches
        .results_streaming("batch_123", &no_betas)
        .await
        .expect("beta batch results_streaming should succeed");

    let requests = server
        .received_requests()
        .await
        .expect("wiremock should capture requests");
    assert_eq!(requests.len(), 1);
    let request = &requests[0];

    assert_eq!(request.method.as_str(), "GET");
    assert_eq!(request.url.path(), "/v1/messages/batches/batch_123/results");
    assert_beta_query(request);
    assert_batch_default_beta_header(request, &[]);
    assert_eq!(
        request.headers.get("accept").and_then(|v| v.to_str().ok()),
        Some("application/x-jsonl")
    );
}

#[tokio::test]
async fn beta_batches_list_with_params_encodes_query_fields() {
    let server = MockServer::start().await;
    let client = build_client(&server);
    let betas = ["batch-feature"];

    Mock::given(method("GET"))
        .and(path("/v1/messages/batches"))
        .and(query_param("beta", "true"))
        .and(query_param("limit", "5"))
        .and(query_param("before_id", "batch_before"))
        .and(query_param("after_id", "batch_after_via_token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .expect(1)
        .mount(&server)
        .await;

    let params = ListParams::new()
        .with_limit(5)
        .with_before_id("batch_before")
        .with_token("batch_after_via_token");

    let _: Value = client
        .beta
        .batches
        .list_with_params(&params, &betas)
        .await
        .expect("beta batches list_with_params should succeed");

    let requests = server
        .received_requests()
        .await
        .expect("wiremock should capture requests");
    assert_eq!(requests.len(), 1);
    assert_batch_default_beta_header(&requests[0], &betas);
}

#[tokio::test]
async fn beta_batches_list_page_next_uses_after_id_for_forward_pagination() {
    let server = MockServer::start().await;
    let client = build_client(&server);
    let betas = ["batch-feature"];

    Mock::given(method("GET"))
        .and(path("/v1/messages/batches"))
        .and(query_param("beta", "true"))
        .and(query_param("limit", "2"))
        .and(query_param_is_missing("after_id"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id": "batch_2"}, {"id": "batch_1"}],
            "has_more": true,
            "first_id": "batch_2",
            "last_id": "batch_1"
        })))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v1/messages/batches"))
        .and(query_param("beta", "true"))
        .and(query_param("limit", "2"))
        .and(query_param("after_id", "batch_1"))
        .and(query_param_is_missing("before_id"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id": "batch_0"}],
            "has_more": false,
            "first_id": "batch_0",
            "last_id": "batch_0"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let params = ListParams::new().with_limit(2);
    let page = client
        .beta
        .batches
        .list_page::<Value>(&params, &betas)
        .await
        .expect("beta batches list_page should succeed");
    let next = page
        .next_page()
        .await
        .expect("beta batches next_page should succeed")
        .expect("beta batches next page should exist");

    assert_eq!(page.data.len(), 2);
    assert_eq!(next.data.len(), 1);
    assert_eq!(next.data[0]["id"], "batch_0");

    let requests = server
        .received_requests()
        .await
        .expect("wiremock should capture requests");
    assert_eq!(requests.len(), 2);
    assert_batch_default_beta_header(&requests[0], &betas);
    assert_batch_default_beta_header(&requests[1], &betas);
}
