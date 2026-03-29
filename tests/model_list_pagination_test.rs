use anthropic_sdk::pagination::page::ListParams;
use anthropic_sdk::Client;
use futures::StreamExt;
use serde_json::{json, Value};
use wiremock::matchers::{method, path, query_param, query_param_is_missing};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn model_list_page_next_uses_after_id_for_forward_pagination() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .and(query_param("limit", "2"))
        .and(query_param_is_missing("after_id"))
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
        .and(query_param("limit", "2"))
        .and(query_param("after_id", "model_1"))
        .and(query_param_is_missing("before_id"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id": "model_0"}],
            "has_more": false,
            "first_id": "model_0",
            "last_id": "model_0"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .api_key("sk-test")
        .build();
    let params = ListParams::new().with_limit(2);

    let page = client
        .models
        .list_page::<Value>(&params)
        .await
        .expect("models.list_page should succeed");
    let next = page
        .next_page()
        .await
        .expect("next page fetch should succeed")
        .expect("next page should exist");

    assert_eq!(page.data.len(), 2);
    assert_eq!(next.data.len(), 1);
    assert_eq!(next.data[0]["id"], "model_0");
}

#[tokio::test]
async fn model_list_page_next_uses_before_id_for_reverse_pagination() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .and(query_param("limit", "1"))
        .and(query_param("before_id", "model_6"))
        .and(query_param_is_missing("after_id"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id": "model_5"}],
            "has_more": true,
            "first_id": "model_5",
            "last_id": "model_5"
        })))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .and(query_param("limit", "1"))
        .and(query_param("before_id", "model_5"))
        .and(query_param_is_missing("after_id"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id": "model_4"}],
            "has_more": false,
            "first_id": "model_4",
            "last_id": "model_4"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .api_key("sk-test")
        .build();
    let params = ListParams::new().with_limit(1).with_before_id("model_6");

    let page = client
        .models
        .list_page::<Value>(&params)
        .await
        .expect("models.list_page should succeed");
    let next = page
        .next_page()
        .await
        .expect("reverse next page fetch should succeed")
        .expect("reverse next page should exist");

    assert_eq!(page.data[0]["id"], "model_5");
    assert_eq!(next.data[0]["id"], "model_4");
}

#[tokio::test]
async fn model_list_auto_paging_streams_across_pages() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .and(query_param("limit", "1"))
        .and(query_param_is_missing("after_id"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id": "model_b"}],
            "has_more": true,
            "first_id": "model_b",
            "last_id": "model_b"
        })))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .and(query_param("limit", "1"))
        .and(query_param("after_id", "model_b"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id": "model_a"}],
            "has_more": false,
            "first_id": "model_a",
            "last_id": "model_a"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder()
        .base_url(server.uri())
        .api_key("sk-test")
        .build();
    let params = ListParams::new().with_limit(1);

    let stream = client
        .models
        .list_auto_paging::<Value>(&params)
        .await
        .expect("models.list_auto_paging should succeed");
    let values = stream
        .collect::<Vec<_>>()
        .await
        .into_iter()
        .map(|result| result.expect("stream page item should decode"))
        .map(|item| item["id"].as_str().unwrap_or_default().to_string())
        .collect::<Vec<_>>();

    assert_eq!(values, vec!["model_b".to_string(), "model_a".to_string()]);
}
