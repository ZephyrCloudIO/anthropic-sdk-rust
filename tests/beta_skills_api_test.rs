use std::time::Duration;

use anthropic_sdk::types::beta::{
    BetaSkillCreateParams, BetaSkillListParams, BetaSkillMultipartFile, BetaSkillSourceFilter,
};
use anthropic_sdk::Client;
use serde_json::{json, Value};
use wiremock::matchers::{any, method, path, query_param, query_param_is_missing};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const DEFAULT_SKILLS_BETA: &str = "skills-2025-10-02";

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

fn query_values(request: &Request, key: &str) -> Vec<String> {
    request
        .url
        .query_pairs()
        .filter(|(candidate, _)| candidate == key)
        .map(|(_, value)| value.to_string())
        .collect()
}

fn assert_skills_default_beta_header(request: &Request, custom: &[&str]) {
    let values = header_values(request, "anthropic-beta");
    assert!(values.contains(&DEFAULT_SKILLS_BETA.to_string()));
    for value in custom {
        assert!(values.contains(&value.to_string()));
    }
    assert_eq!(values.len(), custom.len() + 1);
}

fn assert_multipart_create_contract(request: &Request) {
    let content_type = request
        .headers
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    assert!(content_type.starts_with("multipart/form-data; boundary="));

    let body = String::from_utf8_lossy(&request.body);
    assert!(body.contains("name=\"display_title\""));
    assert!(body.contains("Demo Skill"));
    assert!(body.contains("name=\"files\"; filename=\"demo/SKILL.md\""));
    assert!(body.contains("name=\"files\"; filename=\"demo/config.json\""));
    assert!(body.contains("Content-Type: text/markdown"));
    assert!(body.contains("Content-Type: application/json"));
}

#[tokio::test]
async fn beta_skills_create_get_list_and_delete_use_expected_methods_paths_headers_and_queries() {
    let server = setup_json_server().await;
    let client = build_client(&server);

    let betas = ["skill-feature"];
    let create_params = BetaSkillCreateParams::new()
        .with_display_title("Demo Skill")
        .with_file(
            BetaSkillMultipartFile::new("# Demo\n".as_bytes().to_vec())
                .with_filename("demo/SKILL.md")
                .with_content_type("text/markdown"),
        )
        .with_file(
            BetaSkillMultipartFile::new("{}".as_bytes().to_vec())
                .with_filename("demo/config.json")
                .with_content_type("application/json"),
        );
    let list_params = BetaSkillListParams::new()
        .with_page("skills-page-2")
        .with_limit(12)
        .with_source(BetaSkillSourceFilter::Custom);

    let _: Value = client
        .beta
        .skills
        .create(&create_params, &betas)
        .await
        .expect("beta skills create should succeed");
    let _: Value = client
        .beta
        .skills
        .get("skill_123", &betas)
        .await
        .expect("beta skills get should succeed");
    let _: Value = client
        .beta
        .skills
        .list_with_params(&list_params, &betas)
        .await
        .expect("beta skills list_with_params should succeed");
    let _: Value = client
        .beta
        .skills
        .delete("skill_123", &betas)
        .await
        .expect("beta skills delete should succeed");

    let requests = server
        .received_requests()
        .await
        .expect("wiremock should capture requests");
    assert_eq!(requests.len(), 4);

    assert_eq!(requests[0].method.as_str(), "POST");
    assert_eq!(requests[0].url.path(), "/v1/skills");
    assert_beta_query(&requests[0]);
    assert_skills_default_beta_header(&requests[0], &betas);
    assert_multipart_create_contract(&requests[0]);

    assert_eq!(requests[1].method.as_str(), "GET");
    assert_eq!(requests[1].url.path(), "/v1/skills/skill_123");
    assert_beta_query(&requests[1]);
    assert_skills_default_beta_header(&requests[1], &betas);

    assert_eq!(requests[2].method.as_str(), "GET");
    assert_eq!(requests[2].url.path(), "/v1/skills");
    assert_beta_query(&requests[2]);
    assert_skills_default_beta_header(&requests[2], &betas);
    assert_eq!(query_values(&requests[2], "page"), vec!["skills-page-2"]);
    assert_eq!(query_values(&requests[2], "limit"), vec!["12"]);
    assert_eq!(query_values(&requests[2], "source"), vec!["custom"]);

    assert_eq!(requests[3].method.as_str(), "DELETE");
    assert_eq!(requests[3].url.path(), "/v1/skills/skill_123");
    assert_beta_query(&requests[3]);
    assert_skills_default_beta_header(&requests[3], &betas);
}

#[tokio::test]
async fn beta_skills_list_page_next_uses_page_query_token() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/skills"))
        .and(query_param("beta", "true"))
        .and(query_param("limit", "1"))
        .and(query_param("source", "custom"))
        .and(query_param_is_missing("page"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id": "skill_2"}],
            "has_more": true,
            "next_page": "next-skills-page"
        })))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v1/skills"))
        .and(query_param("beta", "true"))
        .and(query_param("limit", "1"))
        .and(query_param("source", "custom"))
        .and(query_param("page", "next-skills-page"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id": "skill_1"}],
            "has_more": false,
            "next_page": null
        })))
        .expect(1)
        .mount(&server)
        .await;

    let client = build_client(&server);
    let betas = ["skill-feature"];
    let params = BetaSkillListParams::new()
        .with_limit(1)
        .with_source(BetaSkillSourceFilter::Custom);

    let page = client
        .beta
        .skills
        .list_page::<Value>(&params, &betas)
        .await
        .expect("beta skills list_page should succeed");
    let next = page
        .next_page()
        .await
        .expect("skills next page fetch should succeed")
        .expect("skills next page should exist");

    assert_eq!(page.data[0]["id"], "skill_2");
    assert_eq!(next.data[0]["id"], "skill_1");
}

#[tokio::test]
async fn beta_skills_list_with_custom_source_filter_value_is_forward_compatible() {
    let server = setup_json_server().await;
    let client = build_client(&server);
    let betas = ["skill-feature"];
    let params = BetaSkillListParams::new()
        .with_limit(3)
        .with_source(BetaSkillSourceFilter::Other("partner".to_string()));

    let _: Value = client
        .beta
        .skills
        .list_with_params(&params, &betas)
        .await
        .expect("beta skills list_with_params should succeed");

    let requests = server
        .received_requests()
        .await
        .expect("wiremock should capture requests");
    assert_eq!(requests.len(), 1);
    let request = &requests[0];

    assert_eq!(request.method.as_str(), "GET");
    assert_eq!(request.url.path(), "/v1/skills");
    assert_beta_query(request);
    assert_skills_default_beta_header(request, &betas);
    assert_eq!(query_values(request, "limit"), vec!["3"]);
    assert_eq!(query_values(request, "source"), vec!["partner"]);
}

#[tokio::test]
async fn beta_skills_list_page_next_uses_next_page_when_has_more_is_omitted() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/skills"))
        .and(query_param("beta", "true"))
        .and(query_param("limit", "1"))
        .and(query_param_is_missing("page"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id": "skill_2"}],
            "next_page": "next-skills-page"
        })))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v1/skills"))
        .and(query_param("beta", "true"))
        .and(query_param("limit", "1"))
        .and(query_param("page", "next-skills-page"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id": "skill_1"}]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let client = build_client(&server);
    let betas = ["skill-feature"];
    let params = BetaSkillListParams::new().with_limit(1);

    let page = client
        .beta
        .skills
        .list_page::<Value>(&params, &betas)
        .await
        .expect("beta skills list_page should succeed");
    let next = page
        .next_page()
        .await
        .expect("skills next page fetch should succeed")
        .expect("skills next page should exist");

    assert_eq!(page.data[0]["id"], "skill_2");
    assert_eq!(next.data[0]["id"], "skill_1");
}
