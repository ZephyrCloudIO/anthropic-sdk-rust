mod common;

use std::sync::Arc;

use serde_json::{json, Value};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use anthropic_sdk::client::Client;
use anthropic_sdk::tool_runner::runner::BetaToolRunnerBuilder;
use anthropic_sdk::tool_runner::tool::{DynamicTool, ToolError};

use common::{
    cassette_has_error_tool_result, cassette_stop_reasons, cassette_tool_use_count, load_cassette,
    parse_recorded_json,
};

/// Helper: build a Client pointing at the given wiremock server URI.
fn mock_client(server_uri: &str) -> Client {
    Client::builder()
        .base_url(server_uri)
        .api_key("test-key")
        .max_retries(0)
        .build()
}

/// Helper: create a get_weather tool that returns a fixed response.
fn weather_tool(fixed_response: &str) -> Box<DynamicTool> {
    let response = fixed_response.to_string();
    Box::new(DynamicTool::new(
        "get_weather",
        "Get weather",
        json!({
            "type": "object",
            "properties": {
                "city": {"type": "string"},
                "units": {"type": "string", "enum": ["celsius", "fahrenheit"]}
            },
            "required": ["city"]
        }),
        Arc::new(move |_input| {
            let resp = response.clone();
            Box::pin(async move { Ok(Value::String(resp)) })
        }),
    ))
}

/// Helper: create a get_weather tool that always fails (for error cassette).
fn failing_weather_tool() -> Box<DynamicTool> {
    // First call fails, subsequent calls succeed -- but for simplicity, since the
    // error cassette has the first call fail and the second succeed, we use a
    // counter to alternate.
    let call_count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    Box::new(DynamicTool::new(
        "get_weather",
        "Get weather",
        json!({
            "type": "object",
            "properties": {
                "city": {"type": "string"},
                "units": {"type": "string", "enum": ["celsius", "fahrenheit"]}
            },
            "required": ["city"]
        }),
        Arc::new(move |_input| {
            let count = call_count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Box::pin(async move {
                if count == 0 {
                    Err(ToolError::Execution(
                        "Unexpected error, try again".to_string(),
                    ))
                } else {
                    Ok(Value::String("Sunny 68\u{00b0}F".to_string()))
                }
            })
        }),
    ))
}

/// Mount wiremock mocks from cassette interactions in sequential order.
/// In wiremock 0.6, same-priority mocks are matched in insertion order (FIFO),
/// so mounting in order ensures the first interaction is served first, etc.
async fn mount_cassette_responses(server: &MockServer, cassette: &common::VcrCassette) {
    for interaction in cassette.interactions.iter() {
        let response_body: Value = parse_recorded_json(&interaction.response.body);
        Mock::given(method("POST"))
            .and(path("/v1/messages"))
            .respond_with(ResponseTemplate::new(200).set_body_json(response_body))
            .up_to_n_times(1)
            .mount(server)
            .await;
    }
}

/// Parity test: basic tool runner flow replaying the tool_runner_basic cassette.
///
/// The cassette records 2 interactions:
///   1. API returns tool_use (get_weather for San Francisco with fahrenheit)
///   2. API returns end_turn text response
#[tokio::test]
async fn parity_basic_uses_cassette_and_golden_fixtures() {
    let cassette = load_cassette("tool_runner_basic");
    assert_eq!(cassette.version, 1, "cassette version should be 1");
    assert_eq!(
        cassette.interactions.len(),
        2,
        "basic cassette should have 2 interactions"
    );

    let server = MockServer::start().await;
    mount_cassette_responses(&server, &cassette).await;

    let client = mock_client(&server.uri());
    let mut runner = BetaToolRunnerBuilder::new(client, "claude-3-7-sonnet-latest", 512)
        .tool(weather_tool(
            "The weather in San Francisco is 68 degrees fahrenheit.",
        ))
        .messages(vec![json!({
            "role": "user",
            "content": [{"type": "text", "text": "What's the weather in San Francisco? Use fahrenheit."}]
        })])
        .build();

    let result = runner
        .run_to_completion()
        .await
        .expect("parity basic: run_to_completion should succeed");

    // Verify structural parity with cassette
    let stop_reasons = cassette_stop_reasons(&cassette);
    assert!(
        stop_reasons.contains(&"tool_use".to_string()),
        "cassette should contain a tool_use stop reason"
    );
    assert!(
        stop_reasons.contains(&"end_turn".to_string()),
        "cassette should contain an end_turn stop reason"
    );

    // Verify iteration count matches cassette interaction count
    assert_eq!(
        runner.iteration_count(),
        cassette.interactions.len(),
        "iteration count should match cassette interaction count"
    );
    assert!(runner.is_completed(), "runner should be completed");

    // Verify tool_use count from cassette
    let tool_use_count = cassette_tool_use_count(&cassette);
    assert_eq!(tool_use_count, 1, "basic cassette should have 1 tool_use");

    // Verify the final response has end_turn stop_reason
    assert_eq!(
        result
            .get("stop_reason")
            .and_then(|s| s.as_str())
            .expect("result should have stop_reason"),
        "end_turn",
        "final response should have end_turn stop_reason"
    );
}

/// Parity test: concurrent/multi-step tool calls from tool_runner_concurrent cassette.
///
/// The cassette records 4 interactions (SF, NY, London one at a time, then summary).
/// Each iteration calls get_weather for a different city.
#[tokio::test]
async fn parity_concurrent_is_fixture_driven_and_deterministic() {
    let cassette = load_cassette("tool_runner_concurrent");
    assert_eq!(cassette.version, 1, "cassette version should be 1");
    assert_eq!(
        cassette.interactions.len(),
        4,
        "concurrent cassette should have 4 interactions"
    );

    let server = MockServer::start().await;
    mount_cassette_responses(&server, &cassette).await;

    let client = mock_client(&server.uri());
    let mut runner = BetaToolRunnerBuilder::new(client, "claude-3-7-sonnet-latest", 512)
        .tool(weather_tool("Sunny 72\u{00b0}F"))
        .messages(vec![json!({
            "role": "user",
            "content": [{"type": "text", "text": "What's the weather in San Francisco, New York, and London? Check all three cities at once."}]
        })])
        .build();

    let result = runner
        .run_to_completion()
        .await
        .expect("parity concurrent: run_to_completion should succeed");

    // Verify iteration count matches cassette
    assert_eq!(
        runner.iteration_count(),
        cassette.interactions.len(),
        "iteration count should match cassette interaction count (4)"
    );
    assert!(runner.is_completed(), "runner should be completed");

    // Verify tool_use count from cassette: 3 tool calls across 3 iterations
    let tool_use_count = cassette_tool_use_count(&cassette);
    assert_eq!(
        tool_use_count, 3,
        "concurrent cassette should have 3 tool_use blocks total"
    );

    // Verify stop reasons match cassette pattern
    let stop_reasons = cassette_stop_reasons(&cassette);
    let tool_use_stops = stop_reasons
        .iter()
        .filter(|s| s.as_str() == "tool_use")
        .count();
    let end_turn_stops = stop_reasons
        .iter()
        .filter(|s| s.as_str() == "end_turn")
        .count();
    assert_eq!(
        tool_use_stops, 3,
        "should have 3 tool_use stop reasons in cassette"
    );
    assert_eq!(
        end_turn_stops, 1,
        "should have 1 end_turn stop reason in cassette"
    );

    // Verify the final response has end_turn
    assert_eq!(
        result
            .get("stop_reason")
            .and_then(|s| s.as_str())
            .expect("result should have stop_reason"),
        "end_turn",
        "final response should have end_turn stop_reason"
    );
}

/// Parity test: max iterations using the tool_runner_max_iterations cassette.
///
/// The cassette records 2 interactions (both tool_use), matching max_iterations=2
/// where the runner stops after 2 turns even though the model still wants to call tools.
#[tokio::test]
async fn parity_max_iterations_matches_cassette_contract() {
    let cassette = load_cassette("tool_runner_max_iterations");
    assert_eq!(cassette.version, 1, "cassette version should be 1");
    assert_eq!(
        cassette.interactions.len(),
        2,
        "max_iterations cassette should have 2 interactions"
    );

    let server = MockServer::start().await;
    mount_cassette_responses(&server, &cassette).await;

    let client = mock_client(&server.uri());
    let mut runner = BetaToolRunnerBuilder::new(client, "claude-3-7-sonnet-latest", 512)
        .tool(weather_tool("The weather in San Francisco is 20 degrees ."))
        .max_iterations(2)
        .messages(vec![json!({
            "role": "user",
            "content": [{"type": "text", "text": "Check weather in SF and NY, step by step"}]
        })])
        .build();

    let result = runner
        .run_to_completion()
        .await
        .expect("parity max_iterations: run_to_completion should succeed");

    // Runner should stop at max_iterations
    assert!(
        runner.is_completed(),
        "runner should be completed at max_iterations"
    );
    assert_eq!(
        runner.iteration_count(),
        2,
        "iteration count should be 2 (matching max_iterations)"
    );

    // All cassette interactions end with tool_use (the model never got to end_turn)
    let stop_reasons = cassette_stop_reasons(&cassette);
    assert!(
        stop_reasons.iter().all(|s| s == "tool_use"),
        "all cassette interactions should have tool_use stop_reason, got: {:?}",
        stop_reasons
    );

    // Verify the final response still has tool_use (runner stopped mid-conversation)
    assert_eq!(
        result
            .get("stop_reason")
            .and_then(|s| s.as_str())
            .expect("result should have stop_reason"),
        "tool_use",
        "final response should have tool_use stop_reason (runner hit max_iterations before end_turn)"
    );
}

/// Parity test: error recovery using the tool_runner_tool_call_error cassette.
///
/// The cassette records 3 interactions:
///   1. API returns tool_use for get_weather
///   2. After receiving is_error=true tool_result, API retries with another tool_use
///   3. After receiving successful tool_result, API returns end_turn text
#[tokio::test]
async fn parity_error_path_is_cassette_backed_and_offline() {
    let cassette = load_cassette("tool_runner_tool_call_error");
    assert_eq!(cassette.version, 1, "cassette version should be 1");
    assert_eq!(
        cassette.interactions.len(),
        3,
        "error cassette should have 3 interactions"
    );

    // Verify the cassette itself has the is_error pattern
    assert!(
        cassette_has_error_tool_result(&cassette),
        "error cassette should contain is_error=true tool_result"
    );

    let server = MockServer::start().await;
    mount_cassette_responses(&server, &cassette).await;

    let client = mock_client(&server.uri());
    let mut runner = BetaToolRunnerBuilder::new(client, "claude-3-7-sonnet-latest", 512)
        .tool(failing_weather_tool())
        .messages(vec![json!({
            "role": "user",
            "content": [{"type": "text", "text": "Weather in San Francisco?"}]
        })])
        .build();

    let result = runner
        .run_to_completion()
        .await
        .expect("parity error: run_to_completion should succeed");

    // Verify iteration count matches cassette
    assert_eq!(
        runner.iteration_count(),
        cassette.interactions.len(),
        "iteration count should match cassette interaction count (3)"
    );
    assert!(runner.is_completed(), "runner should be completed");

    // Verify there was an is_error=true tool_result in the conversation
    let messages = runner.messages();
    let has_error_result = messages.iter().any(|m| {
        m.get("role").and_then(|r| r.as_str()) == Some("user")
            && m.get("content")
                .and_then(|c| c.as_array())
                .map(|blocks| {
                    blocks.iter().any(|b| {
                        b.get("type").and_then(|t| t.as_str()) == Some("tool_result")
                            && b.get("is_error").and_then(|e| e.as_bool()) == Some(true)
                    })
                })
                .unwrap_or(false)
    });
    assert!(
        has_error_result,
        "conversation should contain a tool_result with is_error=true"
    );

    // Verify the stop reasons match cassette pattern
    let stop_reasons = cassette_stop_reasons(&cassette);
    assert_eq!(
        stop_reasons.last().map(|s| s.as_str()),
        Some("end_turn"),
        "last cassette interaction should have end_turn stop_reason"
    );

    // Verify the final response has end_turn
    assert_eq!(
        result
            .get("stop_reason")
            .and_then(|s| s.as_str())
            .expect("result should have stop_reason"),
        "end_turn",
        "final response should have end_turn stop_reason after error recovery"
    );

    // Verify tool_use count from cassette
    let tool_use_count = cassette_tool_use_count(&cassette);
    assert_eq!(
        tool_use_count, 2,
        "error cassette should have 2 tool_use blocks (first fails, second succeeds)"
    );
}
