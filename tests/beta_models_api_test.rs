use std::time::Duration;

use anthropic_sdk::pagination::page::ListParams;
use anthropic_sdk::Client;
use serde_json::{json, Value};
use wiremock::matchers::{any, header, method, path, query_param, query_param_is_missing};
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
async fn beta_models_list_uses_get_models_path_and_beta_query() {
    let server = setup_json_server().await;
    let client = build_client(&server);
    let no_betas: [&str; 0] = [];

    let _: Value = client
        .beta
        .models
        .list(&no_betas)
        .await
        .expect("beta models list should succeed");

    let requests = server
        .received_requests()
        .await
        .expect("wiremock should capture requests");
    assert_eq!(requests.len(), 1);
    let request = &requests[0];

    assert_eq!(request.method.as_str(), "GET");
    assert_eq!(request.url.path(), "/v1/models");
    assert_beta_query(request);
    assert!(header_values(request, "anthropic-beta").is_empty());
}

#[tokio::test]
async fn beta_models_get_uses_get_model_path_and_explicit_beta_header() {
    let server = setup_json_server().await;
    let client = build_client(&server);
    let betas = ["model-experiment"];

    let _: Value = client
        .beta
        .models
        .get("model_123", &betas)
        .await
        .expect("beta models get should succeed");

    let requests = server
        .received_requests()
        .await
        .expect("wiremock should capture requests");
    assert_eq!(requests.len(), 1);
    let request = &requests[0];

    assert_eq!(request.method.as_str(), "GET");
    assert_eq!(request.url.path(), "/v1/models/model_123");
    assert_beta_query(request);
    assert_eq!(
        header_values(request, "anthropic-beta"),
        vec!["model-experiment"]
    );
}

#[tokio::test]
async fn beta_models_list_with_params_encodes_query_fields() {
    let server = MockServer::start().await;
    let client = build_client(&server);
    let betas = ["model-experiment"];

    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .and(query_param("beta", "true"))
        .and(query_param("limit", "7"))
        .and(query_param("before_id", "model_before"))
        .and(query_param("after_id", "model_after_via_cursor"))
        .and(header("anthropic-beta", "model-experiment"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .expect(1)
        .mount(&server)
        .await;

    let params = ListParams::new()
        .with_limit(7)
        .with_before_id("model_before")
        .with_cursor("model_after_via_cursor");

    let _: Value = client
        .beta
        .models
        .list_with_params(&params, &betas)
        .await
        .expect("beta models list_with_params should succeed");
}

#[tokio::test]
async fn beta_models_list_page_next_uses_after_id_for_forward_pagination() {
    let server = MockServer::start().await;
    let client = build_client(&server);
    let betas = ["model-experiment"];

    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .and(query_param("beta", "true"))
        .and(query_param("limit", "2"))
        .and(query_param_is_missing("after_id"))
        .and(header("anthropic-beta", "model-experiment"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id": "model_2"}, {"id": "model_1"}],
            "has_more": true,
            "first_id": "model_2",
            "last_id": "model_1"
        })))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .and(query_param("beta", "true"))
        .and(query_param("limit", "2"))
        .and(query_param("after_id", "model_1"))
        .and(query_param_is_missing("before_id"))
        .and(header("anthropic-beta", "model-experiment"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id": "model_0"}],
            "has_more": false,
            "first_id": "model_0",
            "last_id": "model_0"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let params = ListParams::new().with_limit(2);
    let page = client
        .beta
        .models
        .list_page::<Value>(&params, &betas)
        .await
        .expect("beta models list_page should succeed");
    let next = page
        .next_page()
        .await
        .expect("beta models next_page should succeed")
        .expect("beta models next page should exist");

    assert_eq!(page.data.len(), 2);
    assert_eq!(next.data.len(), 1);
    assert_eq!(next.data[0]["id"], "model_0");
}
