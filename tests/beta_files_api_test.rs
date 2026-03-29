use std::time::Duration;

use anthropic_sdk::pagination::page::ListParams;
use anthropic_sdk::types::beta::file::{
    BetaFileMultipartUploadRequest, BetaFilePurpose, BetaFileUploadRequest,
};
use anthropic_sdk::Client;
use serde_json::{json, Value};
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const DEFAULT_FILES_BETA: &str = "files-api-2025-04-14";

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

fn assert_files_default_beta_header(request: &Request, custom: &[&str]) {
    let values = header_values(request, "anthropic-beta");
    assert!(values.contains(&DEFAULT_FILES_BETA.to_string()));
    for value in custom {
        assert!(values.contains(&value.to_string()));
    }
    assert_eq!(values.len(), custom.len() + 1);
}

fn assert_multipart_upload(request: &Request) {
    let content_type = request
        .headers
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_string();
    assert!(content_type.starts_with("multipart/form-data; boundary="));

    let body = String::from_utf8_lossy(&request.body);
    assert!(body.contains("name=\"file\""));
    assert!(body.contains("hello world"));
    assert!(body.contains("name=\"filename\""));
    assert!(body.contains("sample.txt"));
    assert!(body.contains("name=\"purpose\""));
    assert!(body.contains("assistants"));
    assert!(body.contains("name=\"media_type\""));
    assert!(body.contains("text/plain"));
}

#[tokio::test]
async fn beta_files_list_delete_get_metadata_and_upload_use_expected_methods_paths_headers_and_multipart_body(
) {
    let server = setup_json_server().await;
    let client = build_client(&server);

    let betas = ["file-feature"];
    let upload = BetaFileMultipartUploadRequest::new(b"hello world".to_vec())
        .with_filename("sample.txt")
        .with_purpose(BetaFilePurpose::Assistants)
        .with_media_type("text/plain");

    let _: Value = client
        .beta
        .files
        .list(&betas)
        .await
        .expect("beta files list should succeed");
    let _: Value = client
        .beta
        .files
        .delete("file_123", &betas)
        .await
        .expect("beta files delete should succeed");
    let _: Value = client
        .beta
        .files
        .get_metadata("file_123", &betas)
        .await
        .expect("beta files get_metadata should succeed");
    let _: Value = client
        .beta
        .files
        .upload(&upload, &betas)
        .await
        .expect("beta files upload should succeed");

    let requests = server
        .received_requests()
        .await
        .expect("wiremock should capture requests");
    assert_eq!(requests.len(), 4);

    assert_eq!(requests[0].method.as_str(), "GET");
    assert_eq!(requests[0].url.path(), "/v1/files");
    assert_beta_query(&requests[0]);
    assert_files_default_beta_header(&requests[0], &betas);

    assert_eq!(requests[1].method.as_str(), "DELETE");
    assert_eq!(requests[1].url.path(), "/v1/files/file_123");
    assert_beta_query(&requests[1]);
    assert_files_default_beta_header(&requests[1], &betas);

    assert_eq!(requests[2].method.as_str(), "GET");
    assert_eq!(requests[2].url.path(), "/v1/files/file_123");
    assert_beta_query(&requests[2]);
    assert_files_default_beta_header(&requests[2], &betas);

    assert_eq!(requests[3].method.as_str(), "POST");
    assert_eq!(requests[3].url.path(), "/v1/files");
    assert_beta_query(&requests[3]);
    assert_files_default_beta_header(&requests[3], &betas);
    assert_multipart_upload(&requests[3]);
}

#[tokio::test]
async fn beta_files_list_with_params_encodes_limit_before_and_after_query_fields() {
    let server = setup_json_server().await;
    let client = build_client(&server);
    let betas = ["file-feature"];
    let params = ListParams::new()
        .with_limit(7)
        .with_before_id("file_before")
        .with_after_id("file_after");

    let _: Value = client
        .beta
        .files
        .list_with_params(&params, &betas)
        .await
        .expect("beta files list_with_params should succeed");

    let requests = server
        .received_requests()
        .await
        .expect("wiremock should capture requests");
    assert_eq!(requests.len(), 1);
    let request = &requests[0];

    assert_eq!(request.method.as_str(), "GET");
    assert_eq!(request.url.path(), "/v1/files");
    assert_beta_query(request);
    assert_files_default_beta_header(request, &betas);

    let query = request
        .url
        .query_pairs()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect::<Vec<_>>();
    assert!(query.contains(&("limit".to_string(), "7".to_string())));
    assert!(query.contains(&("before_id".to_string(), "file_before".to_string())));
    assert!(query.contains(&("after_id".to_string(), "file_after".to_string())));
}

#[tokio::test]
async fn beta_files_download_sets_binary_accept_header() {
    let server = setup_json_server().await;
    let client = build_client(&server);
    let no_betas: [&str; 0] = [];

    client
        .beta
        .files
        .download("file_123", &no_betas)
        .await
        .expect("beta files download should succeed");

    let requests = server
        .received_requests()
        .await
        .expect("wiremock should capture requests");
    assert_eq!(requests.len(), 1);
    let request = &requests[0];

    assert_eq!(request.method.as_str(), "GET");
    assert_eq!(request.url.path(), "/v1/files/file_123/content");
    assert_beta_query(request);
    assert_files_default_beta_header(request, &[]);
    assert_eq!(
        request.headers.get("accept").and_then(|v| v.to_str().ok()),
        Some("application/binary")
    );
}

#[tokio::test]
async fn beta_files_upload_accepts_go_like_file_request_shape_for_multipart() {
    let server = setup_json_server().await;
    let client = build_client(&server);
    let betas = ["file-feature"];
    let upload = BetaFileUploadRequest {
        file: b"hello world".to_vec(),
        filename: Some("sample.txt".to_string()),
        purpose: None,
        data_base64: None,
        mime_type: Some("text/plain".to_string()),
    };

    let _: Value = client
        .beta
        .files
        .upload(&upload, &betas)
        .await
        .expect("beta files upload should succeed");

    let requests = server
        .received_requests()
        .await
        .expect("wiremock should capture requests");
    assert_eq!(requests.len(), 1);

    let request = &requests[0];
    assert_eq!(request.method.as_str(), "POST");
    assert_eq!(request.url.path(), "/v1/files");
    assert_beta_query(request);
    assert_files_default_beta_header(request, &betas);

    let content_type = request
        .headers
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_string();
    assert!(content_type.starts_with("multipart/form-data; boundary="));

    let body = String::from_utf8_lossy(&request.body);
    assert!(body.contains("name=\"file\"; filename=\"sample.txt\""));
    assert!(body.contains("hello world"));
    assert!(body.contains("Content-Type: text/plain"));
}
