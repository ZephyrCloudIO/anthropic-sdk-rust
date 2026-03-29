use std::time::Duration;

use anthropic_sdk::types::beta::{
    BetaSkillMultipartFile, BetaSkillVersionCreateParams, BetaSkillVersionListParams,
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
    assert!(body.contains("name=\"files\"; filename=\"demo/SKILL.md\""));
    assert!(body.contains("name=\"files\"; filename=\"demo/instructions.txt\""));
    assert!(body.contains("Content-Type: text/markdown"));
    assert!(body.contains("Content-Type: text/plain"));
}

#[tokio::test]
async fn beta_skill_versions_create_get_list_and_delete_use_expected_methods_paths_headers_and_queries(
) {
    let server = setup_json_server().await;
    let client = build_client(&server);

    let betas = ["skill-version-feature"];
    let create_params = BetaSkillVersionCreateParams::new()
        .with_file(
            BetaSkillMultipartFile::new("# Demo\n".as_bytes().to_vec())
                .with_filename("demo/SKILL.md")
                .with_content_type("text/markdown"),
        )
        .with_file(
            BetaSkillMultipartFile::new("run this".as_bytes().to_vec())
                .with_filename("demo/instructions.txt")
                .with_content_type("text/plain"),
        );
    let list_params = BetaSkillVersionListParams::new()
        .with_page("versions-page-2")
        .with_limit(5);

    let _: Value = client
        .beta
        .skills
        .versions
        .create("skill_123", &create_params, &betas)
        .await
        .expect("beta skill version create should succeed");
    let _: Value = client
        .beta
        .skills
        .versions
        .get("skill_123", "1759178010641129", &betas)
        .await
        .expect("beta skill version get should succeed");
    let _: Value = client
        .beta
        .skills
        .versions
        .list_with_params("skill_123", &list_params, &betas)
        .await
        .expect("beta skill version list_with_params should succeed");
    let _: Value = client
        .beta
        .skills
        .versions
        .delete("skill_123", "1759178010641129", &betas)
        .await
        .expect("beta skill version delete should succeed");

    let requests = server
        .received_requests()
        .await
        .expect("wiremock should capture requests");
    assert_eq!(requests.len(), 4);

    assert_eq!(requests[0].method.as_str(), "POST");
    assert_eq!(requests[0].url.path(), "/v1/skills/skill_123/versions");
    assert_beta_query(&requests[0]);
    assert_skills_default_beta_header(&requests[0], &betas);
    assert_multipart_create_contract(&requests[0]);

    assert_eq!(requests[1].method.as_str(), "GET");
    assert_eq!(
        requests[1].url.path(),
        "/v1/skills/skill_123/versions/1759178010641129"
    );
    assert_beta_query(&requests[1]);
    assert_skills_default_beta_header(&requests[1], &betas);

    assert_eq!(requests[2].method.as_str(), "GET");
    assert_eq!(requests[2].url.path(), "/v1/skills/skill_123/versions");
    assert_beta_query(&requests[2]);
    assert_skills_default_beta_header(&requests[2], &betas);
    assert_eq!(query_values(&requests[2], "page"), vec!["versions-page-2"]);
    assert_eq!(query_values(&requests[2], "limit"), vec!["5"]);

    assert_eq!(requests[3].method.as_str(), "DELETE");
    assert_eq!(
        requests[3].url.path(),
        "/v1/skills/skill_123/versions/1759178010641129"
    );
    assert_beta_query(&requests[3]);
    assert_skills_default_beta_header(&requests[3], &betas);
}

#[tokio::test]
async fn beta_skill_versions_list_page_next_uses_page_query_token() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/skills/skill_123/versions"))
        .and(query_param("beta", "true"))
        .and(query_param("limit", "1"))
        .and(query_param_is_missing("page"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id": "sv_2"}],
            "has_more": true,
            "next_page": "next-versions-page"
        })))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v1/skills/skill_123/versions"))
        .and(query_param("beta", "true"))
        .and(query_param("limit", "1"))
        .and(query_param("page", "next-versions-page"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id": "sv_1"}],
            "has_more": false,
            "next_page": null
        })))
        .expect(1)
        .mount(&server)
        .await;

    let client = build_client(&server);
    let betas = ["skill-version-feature"];
    let params = BetaSkillVersionListParams::new().with_limit(1);

    let page = client
        .beta
        .skills
        .versions
        .list_page::<Value>("skill_123", &params, &betas)
        .await
        .expect("beta skill versions list_page should succeed");
    let next = page
        .next_page()
        .await
        .expect("skill versions next page fetch should succeed")
        .expect("skill versions next page should exist");

    assert_eq!(page.data[0]["id"], "sv_2");
    assert_eq!(next.data[0]["id"], "sv_1");
}

#[tokio::test]
async fn beta_skill_versions_list_page_next_uses_next_page_when_has_more_is_omitted() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/skills/skill_123/versions"))
        .and(query_param("beta", "true"))
        .and(query_param("limit", "1"))
        .and(query_param_is_missing("page"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id": "sv_2"}],
            "next_page": "next-versions-page"
        })))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v1/skills/skill_123/versions"))
        .and(query_param("beta", "true"))
        .and(query_param("limit", "1"))
        .and(query_param("page", "next-versions-page"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id": "sv_1"}]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let client = build_client(&server);
    let betas = ["skill-version-feature"];
    let params = BetaSkillVersionListParams::new().with_limit(1);

    let page = client
        .beta
        .skills
        .versions
        .list_page::<Value>("skill_123", &params, &betas)
        .await
        .expect("beta skill versions list_page should succeed");
    let next = page
        .next_page()
        .await
        .expect("skill versions next page fetch should succeed")
        .expect("skill versions next page should exist");

    assert_eq!(page.data[0]["id"], "sv_2");
    assert_eq!(next.data[0]["id"], "sv_1");
}
