use anthropic_sdk::types::completion::CompletionRequest;
use anthropic_sdk::Client;
use serde_json::{json, Value};
use wiremock::matchers::{any, body_json, header, method, path, query_param_is_missing};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

fn header_values(request: &Request, name: &str) -> Vec<String> {
    request
        .headers
        .get_all(name)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .map(ToOwned::to_owned)
        .collect()
}

#[tokio::test]
async fn completions_create_contract_non_beta() {
    let server = MockServer::start().await;

    let request_body = json!({
        "model": "claude-2.1",
        "max_tokens_to_sample": 64,
        "prompt": "\n\nHuman: Hello\n\nAssistant:",
    });

    Mock::given(method("POST"))
        .and(path("/v1/complete"))
        .and(query_param_is_missing("beta"))
        .and(header("anthropic-version", "2023-06-01"))
        .and(header("x-api-key", "sk-test"))
        .and(header("accept", "application/json"))
        .and(body_json(&request_body))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"completion": "Hi"})))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .api_key("sk-test")
        .build();

    let response: Value = client
        .completions
        .create(&request_body)
        .await
        .expect("completions.create should succeed");

    assert_eq!(response["completion"], "Hi");
}

#[tokio::test]
async fn completions_create_streaming_sets_sse_accept_and_stream_true() {
    let server = MockServer::start().await;

    let request_body = json!({
        "model": "claude-2.1",
        "prompt": "\n\nHuman: Stream\n\nAssistant:",
        "stream": false,
    });

    let expected_body = json!({
        "model": "claude-2.1",
        "prompt": "\n\nHuman: Stream\n\nAssistant:",
        "stream": true,
    });

    Mock::given(method("POST"))
        .and(path("/v1/complete"))
        .and(query_param_is_missing("beta"))
        .and(header("anthropic-version", "2023-06-01"))
        .and(header("x-api-key", "sk-test"))
        .and(header("accept", "text/event-stream"))
        .and(body_json(&expected_body))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_string("event: completion\ndata: {\"completion\":\"partial\"}\n\n"),
        )
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .api_key("sk-test")
        .build();

    let response = client
        .completions
        .create_streaming(&request_body)
        .await
        .expect("completions.create_streaming should succeed");

    assert!(response.status().is_success());
}

#[tokio::test]
async fn completions_create_typed_sets_beta_headers_and_omits_betas_from_body() {
    let server = MockServer::start().await;

    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "cmpl_123",
            "type": "completion",
            "completion": "Hi",
            "model": "claude-2.1"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .api_key("sk-test")
        .build();

    let params = CompletionRequest {
        model: "claude-2.1".into(),
        prompt: "\n\nHuman: Hello\n\nAssistant:".to_owned(),
        max_tokens_to_sample: 64,
        betas: vec![
            "message-batches-2024-09-24".to_owned(),
            "fine-grained-tool-streaming-2025-05-14".to_owned(),
        ],
        ..Default::default()
    };

    let response = client
        .completions
        .create_typed(&params)
        .await
        .expect("completions.create_typed should succeed");

    assert_eq!(response.id, "cmpl_123");
    assert_eq!(response.completion, "Hi");

    let requests = server
        .received_requests()
        .await
        .expect("mock server should keep request history");
    assert_eq!(requests.len(), 1);
    let request = &requests[0];

    assert_eq!(request.method.as_str(), "POST");
    assert_eq!(request.url.path(), "/v1/complete");
    assert!(request.url.query_pairs().all(|(key, _)| key != "beta"));
    assert_eq!(
        header_values(request, "anthropic-beta"),
        vec![
            "message-batches-2024-09-24".to_owned(),
            "fine-grained-tool-streaming-2025-05-14".to_owned(),
        ]
    );
    assert_eq!(
        request
            .headers
            .get("accept")
            .and_then(|value| value.to_str().ok()),
        Some("application/json")
    );

    let payload: Value =
        serde_json::from_slice(&request.body).expect("request body should be valid json");
    assert_eq!(payload["model"], "claude-2.1");
    assert_eq!(payload["max_tokens_to_sample"], 64);
    assert!(payload.get("betas").is_none());
}

#[tokio::test]
async fn completions_create_streaming_typed_sets_sse_and_forces_stream_true() {
    let server = MockServer::start().await;

    Mock::given(any())
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_string("event: completion\ndata: {\"completion\":\"partial\"}\n\n"),
        )
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .api_key("sk-test")
        .build();

    let params = CompletionRequest {
        model: "claude-2.1".into(),
        prompt: "\n\nHuman: Stream\n\nAssistant:".to_owned(),
        max_tokens_to_sample: 32,
        stream: Some(false),
        betas: vec!["message-batches-2024-09-24".to_owned()],
        ..Default::default()
    };

    let response = client
        .completions
        .create_streaming_typed(&params)
        .await
        .expect("completions.create_streaming_typed should succeed");

    assert!(response.status().is_success());

    let requests = server
        .received_requests()
        .await
        .expect("mock server should keep request history");
    assert_eq!(requests.len(), 1);
    let request = &requests[0];

    assert_eq!(request.method.as_str(), "POST");
    assert_eq!(request.url.path(), "/v1/complete");
    assert!(request.url.query_pairs().all(|(key, _)| key != "beta"));
    assert_eq!(
        request
            .headers
            .get("accept")
            .and_then(|value| value.to_str().ok()),
        Some("text/event-stream")
    );
    assert_eq!(
        header_values(request, "anthropic-beta"),
        vec!["message-batches-2024-09-24".to_owned()]
    );

    let payload: Value =
        serde_json::from_slice(&request.body).expect("request body should be valid json");
    assert_eq!(payload["model"], "claude-2.1");
    assert_eq!(payload["max_tokens_to_sample"], 32);
    assert_eq!(payload["stream"], true);
    assert!(payload.get("betas").is_none());
}
