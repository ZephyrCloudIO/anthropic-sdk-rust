use anthropic_sdk::types::message::MessageStreamEvent;
use anthropic_sdk::types::shared::StopReason;
use futures::{stream, StreamExt};
use serde::Deserialize;

mod error {
    pub use anthropic_sdk::error::*;
}

#[path = "../src/streaming/jsonl.rs"]
mod jsonl;
#[path = "../src/streaming/sse.rs"]
mod sse;

#[derive(Debug, Deserialize, PartialEq)]
struct Payload {
    value: u64,
}

#[tokio::test]
async fn sse_adapter_decodes_json_payloads() {
    let lines: Vec<Result<String, String>> = vec![
        Ok("event: message_delta".to_string()),
        Ok("data: {\"value\":1}".to_string()),
        Ok("".to_string()),
        Ok("data: {\"value\":2}".to_string()),
        Ok("".to_string()),
    ];

    let source = stream::iter(lines);
    let values = sse::SseAdapter::new(source)
        .into_json::<Payload>()
        .collect::<Vec<_>>()
        .await;

    assert_eq!(values.len(), 2);
    assert_eq!(values[0].as_ref().ok(), Some(&Payload { value: 1 }));
    assert_eq!(values[1].as_ref().ok(), Some(&Payload { value: 2 }));
}

#[tokio::test]
async fn sse_adapter_ignores_comments_and_resets_event_across_boundaries() {
    let lines: Vec<Result<String, String>> = vec![
        Ok(": heartbeat".to_string()),
        Ok("".to_string()),
        Ok("event: message_delta".to_string()),
        Ok("data: {\"value\":1}".to_string()),
        Ok("".to_string()),
        Ok("event: ping".to_string()),
        Ok("".to_string()),
        Ok(": still alive".to_string()),
        Ok("data: {\"value\":2}".to_string()),
        Ok("".to_string()),
    ];

    let source = stream::iter(lines);
    let events = sse::SseAdapter::new(source).collect::<Vec<_>>().await;

    assert_eq!(events.len(), 2);
    assert_eq!(
        events[0].as_ref().ok().and_then(|evt| evt.event.as_deref()),
        Some("message_delta")
    );
    assert_eq!(
        events[0].as_ref().ok().map(|evt| evt.data.as_str()),
        Some("{\"value\":1}")
    );
    assert_eq!(
        events[1].as_ref().ok().and_then(|evt| evt.event.as_deref()),
        None
    );
    assert_eq!(
        events[1].as_ref().ok().map(|evt| evt.data.as_str()),
        Some("{\"value\":2}")
    );
}

#[tokio::test]
async fn sse_json_adapter_reports_malformed_json_and_continues() {
    let lines: Vec<Result<String, String>> = vec![
        Ok("data: {\"value\":".to_string()),
        Ok("".to_string()),
        Ok("data: {\"value\":9}".to_string()),
        Ok("".to_string()),
    ];

    let source = stream::iter(lines);
    let values = sse::SseAdapter::new(source)
        .into_json::<Payload>()
        .collect::<Vec<_>>()
        .await;

    assert_eq!(values.len(), 2);
    assert!(matches!(values[0], Err(sse::SseError::Json(_))));
    assert_eq!(values[1].as_ref().ok(), Some(&Payload { value: 9 }));
}

#[tokio::test]
async fn sse_adapter_decodes_message_delta_with_pause_turn_and_extended_usage() {
    let lines: Vec<Result<String, String>> = vec![
        Ok("event: message_delta".to_string()),
        Ok(
            "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"pause_turn\",\"stop_sequence\":null},\"usage\":{\"input_tokens\":10,\"output_tokens\":20,\"cache_creation\":{\"ephemeral_5m_input_tokens\":2,\"ephemeral_1h_input_tokens\":1},\"server_tool_use\":{\"web_fetch_requests\":1,\"web_search_requests\":2},\"service_tier\":\"batch\"}}".to_string(),
        ),
        Ok("".to_string()),
    ];

    let source = stream::iter(lines);
    let values = sse::SseAdapter::new(source)
        .into_json::<MessageStreamEvent>()
        .collect::<Vec<_>>()
        .await;

    assert_eq!(values.len(), 1);
    assert!(matches!(
        values[0].as_ref().ok(),
        Some(MessageStreamEvent::MessageDelta { delta, usage })
            if delta.stop_reason == Some(StopReason::PauseTurn)
                && usage.service_tier.as_ref().map(|tier| tier.as_str()) == Some("batch")
                && usage.server_tool_use.as_ref().and_then(|server| server.web_search_requests) == Some(2)
    ));
}

#[tokio::test]
async fn jsonl_adapter_ignores_empty_lines() {
    let lines: Vec<Result<String, String>> = vec![
        Ok("{\"value\":7}".to_string()),
        Ok("".to_string()),
        Ok("  ".to_string()),
        Ok("{\"value\":8}".to_string()),
    ];

    let source = stream::iter(lines);
    let values = jsonl::JsonlAdapter::<_, String, Payload>::new(source)
        .collect::<Vec<_>>()
        .await;

    assert_eq!(values.len(), 2);
    assert_eq!(values[0].as_ref().ok(), Some(&Payload { value: 7 }));
    assert_eq!(values[1].as_ref().ok(), Some(&Payload { value: 8 }));
}

#[tokio::test]
async fn jsonl_adapter_handles_whitespace_and_malformed_lines() {
    let lines: Vec<Result<String, String>> = vec![
        Ok("  ".to_string()),
        Ok(" \t{\"value\":11}\n".to_string()),
        Ok("{\"value\":".to_string()),
        Ok("\t".to_string()),
        Ok("{\"value\":12}".to_string()),
    ];

    let source = stream::iter(lines);
    let values = jsonl::JsonlAdapter::<_, String, Payload>::new(source)
        .collect::<Vec<_>>()
        .await;

    assert_eq!(values.len(), 3);
    assert_eq!(values[0].as_ref().ok(), Some(&Payload { value: 11 }));
    assert!(matches!(values[1], Err(jsonl::JsonlError::Json(_))));
    assert_eq!(values[2].as_ref().ok(), Some(&Payload { value: 12 }));
}
