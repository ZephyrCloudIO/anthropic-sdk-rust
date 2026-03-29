use anthropic_sdk::types::batch::{
    BatchProcessingStatus, MessageBatch, MessageBatchResult, MessageBatchResultItem,
};
use anthropic_sdk::types::beta::{
    BetaBatchProcessingStatus, BetaMessageBatch, BetaMessageBatchResult,
};
use serde_json::json;

fn succeeded_result_payload() -> serde_json::Value {
    json!({
        "custom_id": "req-1",
        "result": {
            "type": "succeeded",
            "message": {
                "id": "msg_123",
                "type": "message",
                "role": "assistant",
                "content": [{"type": "text", "text": "done"}],
                "model": "claude-3-7-sonnet-20250219",
                "usage": {
                    "input_tokens": 12,
                    "output_tokens": 4
                }
            }
        }
    })
}

fn errored_result_payload(error: serde_json::Value) -> serde_json::Value {
    json!({
        "custom_id": "req-err",
        "result": {
            "type": "errored",
            "error": error
        }
    })
}

#[test]
fn message_batch_deserializes_go_like_payload() {
    let batch: MessageBatch = serde_json::from_value(json!({
        "id": "batch_123",
        "type": "message_batch",
        "processing_status": "ended",
        "request_counts": {
            "processing": 0,
            "succeeded": 1,
            "errored": 1,
            "canceled": 0,
            "expired": 0
        },
        "created_at": "2025-02-01T00:00:00Z",
        "ended_at": "2025-02-01T00:01:00Z",
        "expires_at": "2025-02-02T00:00:00Z",
        "cancel_initiated_at": null,
        "results_url": "https://api.example.test/results.jsonl",
        "archived_at": "2025-02-03T00:00:00Z"
    }))
    .expect("deserialize non-beta go-like message batch payload");

    assert_eq!(batch.id, "batch_123");
    assert!(matches!(
        batch.processing_status,
        BatchProcessingStatus::Ended
    ));
    assert_eq!(batch.request_counts.succeeded, 1);
    assert_eq!(
        batch.results_url.as_deref(),
        Some("https://api.example.test/results.jsonl")
    );
}

#[test]
fn message_batch_result_deserializes_succeeded_and_error_envelope_shapes() {
    let succeeded: MessageBatchResultItem = serde_json::from_value(succeeded_result_payload())
        .expect("deserialize non-beta succeeded batch result");
    assert!(matches!(
        succeeded.result,
        MessageBatchResult::Succeeded { ref message } if message.id == "msg_123"
    ));

    let direct_error: MessageBatchResultItem =
        serde_json::from_value(errored_result_payload(json!({
            "type": "invalid_request_error",
            "message": "invalid prompt"
        })))
        .expect("deserialize non-beta errored result with direct error");
    assert!(matches!(
        direct_error.result,
        MessageBatchResult::Errored { ref error }
            if error.kind == "invalid_request_error" && error.message == "invalid prompt"
    ));

    let enveloped_error: MessageBatchResultItem =
        serde_json::from_value(errored_result_payload(json!({
            "type": "error",
            "request_id": "req_123",
            "error": {
                "type": "invalid_request_error",
                "message": "wrapped error"
            }
        })))
        .expect("deserialize non-beta errored result with shared error envelope");
    assert!(matches!(
        enveloped_error.result,
        MessageBatchResult::Errored { ref error }
            if error.kind == "invalid_request_error" && error.message == "wrapped error"
    ));
}

#[test]
fn message_batch_result_rejects_invalid_error_shape() {
    let invalid = serde_json::from_value::<MessageBatchResultItem>(errored_result_payload(json!({
        "type": "error",
        "request_id": "req_123"
    })));
    assert!(invalid.is_err());
}

#[test]
fn beta_message_batch_deserializes_go_like_payload() {
    let batch: BetaMessageBatch = serde_json::from_value(json!({
        "id": "batch_beta_123",
        "type": "message_batch",
        "processing_status": "in_progress",
        "request_counts": {
            "processing": 2,
            "succeeded": 0,
            "errored": 0,
            "canceled": 0,
            "expired": 0
        },
        "created_at": "2025-02-01T00:00:00Z",
        "expires_at": "2025-02-02T00:00:00Z",
        "archived_at": "2025-02-03T00:00:00Z"
    }))
    .expect("deserialize beta go-like message batch payload");

    assert_eq!(batch.id, "batch_beta_123");
    assert!(matches!(
        batch.processing_status,
        BetaBatchProcessingStatus::InProgress
    ));
    assert_eq!(batch.request_counts.processing, 2);
}

#[test]
fn beta_message_batch_result_deserializes_succeeded_and_error_envelope_shapes() {
    let succeeded: anthropic_sdk::types::beta::BetaMessageBatchResultItem =
        serde_json::from_value(succeeded_result_payload())
            .expect("deserialize beta succeeded batch result");
    assert!(matches!(
        succeeded.result,
        BetaMessageBatchResult::Succeeded { ref message } if message.id == "msg_123"
    ));

    let direct_error: anthropic_sdk::types::beta::BetaMessageBatchResultItem =
        serde_json::from_value(errored_result_payload(json!({
            "type": "invalid_request_error",
            "message": "invalid prompt"
        })))
        .expect("deserialize beta errored result with direct error");
    assert!(matches!(
        direct_error.result,
        BetaMessageBatchResult::Errored { ref error }
            if error.kind == "invalid_request_error" && error.message == "invalid prompt"
    ));

    let enveloped_error: anthropic_sdk::types::beta::BetaMessageBatchResultItem =
        serde_json::from_value(errored_result_payload(json!({
            "type": "error",
            "request_id": "req_999",
            "error": {
                "type": "invalid_request_error",
                "message": "wrapped beta error"
            }
        })))
        .expect("deserialize beta errored result with shared error envelope");
    assert!(matches!(
        enveloped_error.result,
        BetaMessageBatchResult::Errored { ref error }
            if error.kind == "invalid_request_error" && error.message == "wrapped beta error"
    ));
}

#[test]
fn beta_message_batch_result_rejects_invalid_error_shape() {
    let invalid = serde_json::from_value::<anthropic_sdk::types::beta::BetaMessageBatchResultItem>(
        errored_result_payload(json!({
            "type": "error",
            "request_id": "req_999"
        })),
    );
    assert!(invalid.is_err());
}
