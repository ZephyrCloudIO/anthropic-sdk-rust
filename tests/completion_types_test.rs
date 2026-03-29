use anthropic_sdk::types::completion::{Completion, CompletionRequest, CompletionStreamEvent};
use anthropic_sdk::types::shared::StopReason;
use serde_json::json;

#[test]
fn completion_request_omits_betas_from_json_payload() {
    let request = CompletionRequest {
        model: "claude-2.1".into(),
        prompt: "\n\nHuman: Hello\n\nAssistant:".to_owned(),
        max_tokens_to_sample: 256,
        betas: vec!["message-batches-2024-09-24".to_owned()],
        ..Default::default()
    };

    let body = serde_json::to_value(&request).expect("serialize completion request");
    assert_eq!(body["model"], "claude-2.1");
    assert_eq!(body["max_tokens_to_sample"], 256);
    assert!(body.get("betas").is_none());
}

#[test]
fn completion_stream_event_deserializes_completion_variant() {
    let event: CompletionStreamEvent = serde_json::from_value(json!({
        "type": "completion",
        "completion": "partial",
        "stop_reason": "stop_sequence",
        "stop": "END",
        "model": "claude-2.1"
    }))
    .expect("deserialize completion event");

    assert!(matches!(
        event,
        CompletionStreamEvent::Completion {
            completion,
            stop_reason: Some(StopReason::StopSequence),
            stop: Some(stop),
            ..
        } if completion == "partial" && stop == "END"
    ));
}

#[test]
fn completion_response_deserializes_stop_reason_and_usage() {
    let completion: Completion = serde_json::from_value(json!({
        "id": "cmpl_123",
        "type": "completion",
        "completion": "Hello!",
        "model": "claude-2.1",
        "stop_reason": "max_tokens",
        "usage": {
            "input_tokens": 10,
            "output_tokens": 5
        }
    }))
    .expect("deserialize completion response");

    assert_eq!(completion.id, "cmpl_123");
    assert_eq!(completion.stop_reason, Some(StopReason::MaxTokens));
    assert_eq!(completion.usage.input_tokens, Some(10));
    assert_eq!(completion.usage.output_tokens, Some(5));
}
