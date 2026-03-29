use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anthropic_sdk::client::{ClientError, Next, Result as ClientResult};
use anthropic_sdk::config::Middleware;
use anthropic_sdk::Client;
use futures::future::BoxFuture;
use serde_json::{json, Value};
use wiremock::matchers::{header, method, path, query_param_is_missing};
use wiremock::{Mock, MockServer, ResponseTemplate};

const MODELS_PATH: &str = "/v1/models";

#[derive(Clone, Default)]
struct AttemptCounterMiddleware {
    attempts: Arc<AtomicUsize>,
}

impl Middleware for AttemptCounterMiddleware {
    fn handle<'a>(
        &'a self,
        request: reqwest::Request,
        next: Next<'a>,
    ) -> BoxFuture<'a, ClientResult<reqwest::Response>> {
        self.attempts.fetch_add(1, Ordering::SeqCst);
        next.run(request)
    }
}

#[tokio::test]
async fn retries_408_409_429_and_5xx_statuses() {
    for status in [408_u16, 409_u16, 429_u16, 500_u16] {
        let server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path(MODELS_PATH))
            .and(query_param_is_missing("beta"))
            .and(header("x-stainless-retry-count", "0"))
            .respond_with(
                ResponseTemplate::new(status)
                    .insert_header("retry-after-ms", "0")
                    .set_body_json(json!({"error": "retry"})),
            )
            .expect(1)
            .mount(&server)
            .await;

        Mock::given(method("GET"))
            .and(path(MODELS_PATH))
            .and(query_param_is_missing("beta"))
            .and(header("x-stainless-retry-count", "1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
            .expect(1)
            .mount(&server)
            .await;

        let client = test_client(server.uri(), 1);
        let response: Value = client
            .models
            .list()
            .await
            .expect("retryable status should succeed after retry");
        assert_eq!(response["data"], json!([]), "status={status}");

        assert_eq!(request_count(&server).await, 2, "status={status}");
    }
}

#[tokio::test]
async fn respects_retry_after_ms_delay() {
    let server = MockServer::start().await;
    let delay_ms = 120_u64;

    Mock::given(method("GET"))
        .and(path(MODELS_PATH))
        .and(query_param_is_missing("beta"))
        .and(header("x-stainless-retry-count", "0"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("retry-after-ms", delay_ms.to_string())
                .set_body_json(json!({"error": "rate limited"})),
        )
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path(MODELS_PATH))
        .and(query_param_is_missing("beta"))
        .and(header("x-stainless-retry-count", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .expect(1)
        .mount(&server)
        .await;

    let client = test_client(server.uri(), 1);
    let started = Instant::now();
    let request = tokio::spawn(async move { client.models.list::<Value>().await });
    let response: Value = request
        .await
        .expect("retry task should join")
        .expect("request should succeed after retry");
    assert_eq!(response["data"], json!([]));
    assert_eq!(request_count(&server).await, 2);
    assert!(
        started.elapsed() >= Duration::from_millis(80),
        "expected retry-after-ms delay to be applied"
    );
}

#[tokio::test]
async fn respects_retry_after_seconds_delay() {
    let server = MockServer::start().await;
    let delay_seconds = 1_u64;

    Mock::given(method("GET"))
        .and(path(MODELS_PATH))
        .and(query_param_is_missing("beta"))
        .and(header("x-stainless-retry-count", "0"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("retry-after", delay_seconds.to_string())
                .set_body_json(json!({"error": "rate limited"})),
        )
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path(MODELS_PATH))
        .and(query_param_is_missing("beta"))
        .and(header("x-stainless-retry-count", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .expect(1)
        .mount(&server)
        .await;

    let client = test_client(server.uri(), 1);
    let started = Instant::now();
    let request = tokio::spawn(async move { client.models.list::<Value>().await });
    let response: Value = request
        .await
        .expect("retry task should join")
        .expect("request should succeed after retry");
    assert_eq!(response["data"], json!([]));
    assert_eq!(request_count(&server).await, 2);
    assert!(
        started.elapsed() >= Duration::from_millis(900),
        "expected numeric retry-after delay to be applied"
    );
}

#[tokio::test]
async fn parses_retry_after_http_date_and_retries_immediately_when_expired() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path(MODELS_PATH))
        .and(query_param_is_missing("beta"))
        .and(header("x-stainless-retry-count", "0"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("retry-after", "Sun, 06 Nov 1994 08:49:37 GMT")
                .set_body_json(json!({"error": "rate limited"})),
        )
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path(MODELS_PATH))
        .and(query_param_is_missing("beta"))
        .and(header("x-stainless-retry-count", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .expect(1)
        .mount(&server)
        .await;

    let client = test_client(server.uri(), 1);
    let started = Instant::now();
    let request = tokio::spawn(async move { client.models.list::<Value>().await });
    let response: Value = request
        .await
        .expect("retry task should join")
        .expect("request should succeed after retry");
    assert_eq!(response["data"], json!([]));
    assert_eq!(request_count(&server).await, 2);
    assert!(
        started.elapsed() < Duration::from_millis(400),
        "expired retry-after http-date should retry immediately"
    );
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn retries_transport_errors_until_max_retries() {
    let middleware = AttemptCounterMiddleware::default();
    let attempts = middleware.attempts.clone();

    let base_url = closed_localhost_url();
    let client = Client::builder()
        .base_url(base_url)
        .api_key("sk-test")
        .max_retries(2)
        .timeout(Duration::from_secs(1))
        .with_middleware(middleware)
        .build();

    let request = tokio::spawn(async move { client.models.list::<Value>().await });

    tokio::task::yield_now().await;
    tokio::time::advance(Duration::from_secs(10)).await;
    let result = request.await.expect("retry task should join");

    assert!(matches!(result, Err(ClientError::Transport(_))));
    assert_eq!(attempts.load(Ordering::SeqCst), 3);
}

fn test_client(base_url: String, max_retries: u32) -> Client {
    Client::builder()
        .base_url(base_url)
        .api_key("sk-test")
        .max_retries(max_retries)
        .build()
}

fn closed_localhost_url() -> String {
    let listener =
        std::net::TcpListener::bind("127.0.0.1:0").expect("should bind ephemeral localhost port");
    let address = listener
        .local_addr()
        .expect("ephemeral localhost port should have local address");
    drop(listener);
    format!("http://{address}")
}

async fn request_count(server: &MockServer) -> usize {
    server
        .received_requests()
        .await
        .expect("wiremock should expose received requests")
        .len()
}
