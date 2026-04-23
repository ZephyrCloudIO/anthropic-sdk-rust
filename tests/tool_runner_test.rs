use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use serde_json::{json, Value};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use anthropic_sdk::client::Client;
use anthropic_sdk::tool_runner::runner::BetaToolRunnerBuilder;
use anthropic_sdk::tool_runner::tool::{DynamicTool, ToolError};

/// Helper: build a Client pointing at the given wiremock server URI.
fn mock_client(server_uri: &str) -> Client {
    Client::builder()
        .base_url(server_uri)
        .api_key("test-key")
        .max_retries(0)
        .build()
}

/// Helper: a standard API response with one tool_use block.
fn tool_use_response(tool_use_id: &str, tool_name: &str, input: Value) -> Value {
    json!({
        "id": "msg_01",
        "type": "message",
        "role": "assistant",
        "content": [{
            "type": "tool_use",
            "id": tool_use_id,
            "name": tool_name,
            "input": input,
        }],
        "model": "claude-sonnet-4-5-20250929",
        "stop_reason": "tool_use",
        "usage": {"input_tokens": 100, "output_tokens": 50}
    })
}

/// Helper: a standard API response with a final text block (no tool_use).
fn text_response(text: &str) -> Value {
    json!({
        "id": "msg_02",
        "type": "message",
        "role": "assistant",
        "content": [{
            "type": "text",
            "text": text,
        }],
        "model": "claude-sonnet-4-5-20250929",
        "stop_reason": "end_turn",
        "usage": {"input_tokens": 200, "output_tokens": 30}
    })
}

/// Helper: create a simple get_weather DynamicTool that returns a fixed string.
fn weather_tool(fixed_response: &str) -> Box<DynamicTool> {
    let response = fixed_response.to_string();
    Box::new(DynamicTool::new(
        "get_weather",
        "Get weather for a city",
        json!({
            "type": "object",
            "properties": {
                "city": {"type": "string"}
            },
            "required": ["city"]
        }),
        Arc::new(move |_input| {
            let resp = response.clone();
            Box::pin(async move { Ok(Value::String(resp)) })
        }),
    ))
}

#[tokio::test]
async fn tool_runner_basic_execution() {
    let server = MockServer::start().await;

    // First API call: return a tool_use block (mounted first = served first in wiremock 0.6)
    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .respond_with(ResponseTemplate::new(200).set_body_json(tool_use_response(
            "toolu_01",
            "get_weather",
            json!({"city": "London"}),
        )))
        .up_to_n_times(1)
        .mount(&server)
        .await;

    // Second API call: return a final text response
    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(text_response("The weather in London is sunny, 72F.")),
        )
        .up_to_n_times(1)
        .mount(&server)
        .await;

    let client = mock_client(&server.uri());
    let mut runner = BetaToolRunnerBuilder::new(client, "claude-sonnet-4-5-20250929", 1024)
        .tool(weather_tool("Sunny, 72F"))
        .messages(vec![json!({
            "role": "user",
            "content": [{"type": "text", "text": "What is the weather in London?"}]
        })])
        .build();

    let result = runner
        .run_to_completion()
        .await
        .expect("run_to_completion should succeed");

    // The final response should contain text content
    let content = result
        .get("content")
        .and_then(|c| c.as_array())
        .expect("response should have content array");
    assert!(
        content
            .iter()
            .any(|b| b.get("type").and_then(|t| t.as_str()) == Some("text")),
        "final response should have a text block"
    );

    // Iteration count: one tool call turn + one final text turn = 2
    assert_eq!(
        runner.iteration_count(),
        2,
        "should have exactly 2 iterations (tool call + final)"
    );
    assert!(runner.is_completed(), "runner should be completed");
}

#[tokio::test]
async fn tool_runner_concurrent_tools() {
    let server = MockServer::start().await;
    let call_counter = Arc::new(AtomicUsize::new(0));

    // First API call: return two tool_use blocks (concurrent)
    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "msg_01",
            "type": "message",
            "role": "assistant",
            "content": [
                {
                    "type": "tool_use",
                    "id": "toolu_01",
                    "name": "get_weather",
                    "input": {"city": "London"}
                },
                {
                    "type": "tool_use",
                    "id": "toolu_02",
                    "name": "get_weather",
                    "input": {"city": "Paris"}
                }
            ],
            "model": "claude-sonnet-4-5-20250929",
            "stop_reason": "tool_use",
            "usage": {"input_tokens": 100, "output_tokens": 80}
        })))
        .up_to_n_times(1)
        .mount(&server)
        .await;

    // Second API call: return final text
    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(text_response("London is sunny. Paris is rainy.")),
        )
        .up_to_n_times(1)
        .mount(&server)
        .await;

    let counter_clone = call_counter.clone();
    let tool = Box::new(DynamicTool::new(
        "get_weather",
        "Get weather for a city",
        json!({
            "type": "object",
            "properties": {
                "city": {"type": "string"}
            },
            "required": ["city"]
        }),
        Arc::new(move |_input| {
            counter_clone.fetch_add(1, Ordering::SeqCst);
            Box::pin(async move { Ok(Value::String("Sunny 72F".to_string())) })
        }),
    ));

    let client = mock_client(&server.uri());
    let mut runner = BetaToolRunnerBuilder::new(client, "claude-sonnet-4-5-20250929", 1024)
        .tool(tool)
        .messages(vec![json!({
            "role": "user",
            "content": [{"type": "text", "text": "Weather in London and Paris?"}]
        })])
        .build();

    let _result = runner
        .run_to_completion()
        .await
        .expect("run_to_completion should succeed");

    // Both tools should have been called
    assert_eq!(
        call_counter.load(Ordering::SeqCst),
        2,
        "both tool_use blocks should have been executed"
    );
    assert_eq!(runner.iteration_count(), 2, "should have 2 iterations");
    assert!(runner.is_completed(), "runner should be completed");
}

#[tokio::test]
async fn tool_runner_max_iterations() {
    let server = MockServer::start().await;

    // Always return tool_use -- simulating an infinite loop (no up_to_n_times limit)
    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .respond_with(ResponseTemplate::new(200).set_body_json(tool_use_response(
            "toolu_loop",
            "get_weather",
            json!({"city": "Infinite"}),
        )))
        .mount(&server)
        .await;

    let client = mock_client(&server.uri());
    let mut runner = BetaToolRunnerBuilder::new(client, "claude-sonnet-4-5-20250929", 1024)
        .tool(weather_tool("still looping"))
        .max_iterations(2)
        .messages(vec![json!({
            "role": "user",
            "content": [{"type": "text", "text": "Weather?"}]
        })])
        .build();

    let _result = runner
        .run_to_completion()
        .await
        .expect("run_to_completion should succeed");

    assert!(
        runner.is_completed(),
        "runner should be completed after hitting max iterations"
    );
    assert_eq!(
        runner.iteration_count(),
        2,
        "should have stopped at max_iterations (2)"
    );
}

#[tokio::test]
async fn tool_runner_error_recovery() {
    let server = MockServer::start().await;

    // First API call: request the failing tool
    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .respond_with(ResponseTemplate::new(200).set_body_json(tool_use_response(
            "toolu_err",
            "failing_tool",
            json!({"query": "test"}),
        )))
        .up_to_n_times(1)
        .mount(&server)
        .await;

    // Second API call: after receiving is_error=true result, return final text
    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(text_response("I encountered an error but recovered.")),
        )
        .up_to_n_times(1)
        .mount(&server)
        .await;

    let failing_tool = Box::new(DynamicTool::new(
        "failing_tool",
        "A tool that always fails",
        json!({
            "type": "object",
            "properties": {"query": {"type": "string"}},
            "required": ["query"]
        }),
        Arc::new(|_input| {
            Box::pin(async move {
                Err(ToolError::Execution(
                    "Unexpected error, try again".to_string(),
                ))
            })
        }),
    ));

    let client = mock_client(&server.uri());
    let mut runner = BetaToolRunnerBuilder::new(client, "claude-sonnet-4-5-20250929", 1024)
        .tool(failing_tool)
        .messages(vec![json!({
            "role": "user",
            "content": [{"type": "text", "text": "Do something"}]
        })])
        .build();

    let result = runner
        .run_to_completion()
        .await
        .expect("run_to_completion should succeed despite tool error");

    // The conversation should have completed (tool error is recoverable, not fatal)
    assert!(
        runner.is_completed(),
        "runner should complete after error recovery"
    );
    assert_eq!(
        runner.iteration_count(),
        2,
        "should have 2 iterations (error + final)"
    );

    // Verify the error was sent back as is_error=true in the messages
    let messages = runner.messages();
    let tool_result_msg = messages.iter().find(|m| {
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
        tool_result_msg.is_some(),
        "conversation should contain a tool_result with is_error=true"
    );

    // Verify the final response has text
    let content = result
        .get("content")
        .and_then(|c| c.as_array())
        .expect("final response should have content");
    assert!(
        content
            .iter()
            .any(|b| b.get("type").and_then(|t| t.as_str()) == Some("text")),
        "final response should have a text block"
    );
}

#[tokio::test]
async fn tool_runner_unknown_tool() {
    let server = MockServer::start().await;

    // First API call: requests a tool that is NOT registered
    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .respond_with(ResponseTemplate::new(200).set_body_json(tool_use_response(
            "toolu_unknown",
            "nonexistent_tool",
            json!({"x": 1}),
        )))
        .up_to_n_times(1)
        .mount(&server)
        .await;

    // Second API call: after receiving the "not found" error, return final text
    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(text_response("I could not find the tool.")),
        )
        .up_to_n_times(1)
        .mount(&server)
        .await;

    let client = mock_client(&server.uri());
    // Register only get_weather -- not nonexistent_tool
    let mut runner = BetaToolRunnerBuilder::new(client, "claude-sonnet-4-5-20250929", 1024)
        .tool(weather_tool("Sunny"))
        .messages(vec![json!({
            "role": "user",
            "content": [{"type": "text", "text": "Use nonexistent_tool please"}]
        })])
        .build();

    let _result = runner
        .run_to_completion()
        .await
        .expect("run_to_completion should succeed");

    // Find the tool_result with is_error and "not found" message
    let messages = runner.messages();
    let not_found_result = messages.iter().find(|m| {
        m.get("role").and_then(|r| r.as_str()) == Some("user")
            && m.get("content")
                .and_then(|c| c.as_array())
                .map(|blocks| {
                    blocks.iter().any(|b| {
                        b.get("type").and_then(|t| t.as_str()) == Some("tool_result")
                            && b.get("is_error").and_then(|e| e.as_bool()) == Some(true)
                            && b.get("content")
                                .and_then(|c| c.as_str())
                                .map(|s| s.contains("not found"))
                                .unwrap_or(false)
                    })
                })
                .unwrap_or(false)
    });
    assert!(
        not_found_result.is_some(),
        "conversation should contain a tool_result with is_error=true and 'not found' message"
    );
    assert!(runner.is_completed(), "runner should be completed");
}

#[tokio::test]
async fn tool_runner_multiple_iterations() {
    let server = MockServer::start().await;

    // Mount in sequential order (wiremock 0.6: first mounted = first served)

    // Iteration 1: tool_use (get_weather for SF)
    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .respond_with(ResponseTemplate::new(200).set_body_json(tool_use_response(
            "toolu_01",
            "get_weather",
            json!({"city": "San Francisco"}),
        )))
        .up_to_n_times(1)
        .mount(&server)
        .await;

    // Iteration 2: tool_use (get_weather for NY)
    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .respond_with(ResponseTemplate::new(200).set_body_json(tool_use_response(
            "toolu_02",
            "get_weather",
            json!({"city": "New York"}),
        )))
        .up_to_n_times(1)
        .mount(&server)
        .await;

    // Iteration 3: tool_use (get_weather for London)
    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .respond_with(ResponseTemplate::new(200).set_body_json(tool_use_response(
            "toolu_03",
            "get_weather",
            json!({"city": "London"}),
        )))
        .up_to_n_times(1)
        .mount(&server)
        .await;

    // Iteration 4: final text
    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(text_response("SF: 72F, NY: 68F, London: 60F")),
        )
        .up_to_n_times(1)
        .mount(&server)
        .await;

    let client = mock_client(&server.uri());
    let mut runner = BetaToolRunnerBuilder::new(client, "claude-sonnet-4-5-20250929", 1024)
        .tool(weather_tool("Weather data"))
        .messages(vec![json!({
            "role": "user",
            "content": [{"type": "text", "text": "Weather in SF, NY, and London step by step?"}]
        })])
        .build();

    let result = runner
        .run_to_completion()
        .await
        .expect("run_to_completion should succeed");

    assert_eq!(
        runner.iteration_count(),
        4,
        "should have 4 iterations (3 tool calls + 1 final)"
    );
    assert!(runner.is_completed(), "runner should be completed");

    // Verify conversation history contains all turns
    let messages = runner.messages();
    // At minimum: 1 initial user + 4 assistant + 3 tool-result user = 8 messages
    assert!(
        messages.len() >= 8,
        "conversation should have at least 8 messages, got {}",
        messages.len()
    );

    // Verify the final response has text content
    let content = result
        .get("content")
        .and_then(|c| c.as_array())
        .expect("final response should have content array");
    assert!(
        content
            .iter()
            .any(|b| b.get("type").and_then(|t| t.as_str()) == Some("text")),
        "final response should have a text block"
    );
}
