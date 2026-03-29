use anthropic_sdk::types::beta::{
    BetaMessageCountTokensRequest, BetaMessageDeltaUsage, BetaMessageRequest, BetaMessageResponse,
    BetaMessageStreamEnvelope, BetaMessageStreamEvent, BetaMessageTokensCount, BetaRequestSpeed,
    BetaStopReason, BetaTypedOrRaw,
};
use serde_json::{json, Value};

#[test]
fn beta_message_request_round_trips_go_typed_fields() {
    let fixture = json!({
        "model": "claude-3-7-sonnet",
        "max_tokens": 256,
        "messages": [{"role": "user", "content": "Hello"}],
        "speed": "fast",
        "context_management": {
            "edits": [
                {
                    "type": "clear_tool_uses_20250919",
                    "exclude_tools": ["web_search"]
                }
            ]
        },
        "mcp_servers": [
            {
                "name": "docs",
                "type": "url",
                "url": "https://mcp.example",
                "tool_configuration": {
                    "enabled": true,
                    "allowed_tools": ["search"]
                }
            }
        ],
        "output_format": {
            "type": "json_schema",
            "schema": {
                "type": "object",
                "properties": {
                    "summary": {"type": "string"}
                }
            }
        }
    });

    let request: BetaMessageRequest =
        serde_json::from_value(fixture.clone()).expect("deserialize beta message request");

    assert!(matches!(
        request.context_management,
        Some(BetaTypedOrRaw::Typed(_))
    ));
    assert!(matches!(
        request.mcp_servers.as_slice(),
        [BetaTypedOrRaw::Typed(_)]
    ));
    assert!(matches!(
        request.output_format,
        Some(BetaTypedOrRaw::Typed(_))
    ));

    let body = serde_json::to_value(request).expect("serialize beta message request");
    assert_eq!(body, fixture);
    assert!(body.get("params").is_none());
    assert!(body.get("betas").is_none());
}

#[test]
fn beta_count_tokens_request_serializes_flattened_count_shape_without_max_tokens() {
    let request: BetaMessageCountTokensRequest = serde_json::from_value(json!({
        "model": "claude-3-7-sonnet",
        "messages": [{"role": "user", "content": "Count me"}],
        "speed": "standard",
        "context_management": {"edits": []}
    }))
    .expect("deserialize beta count tokens request");

    let body = serde_json::to_value(request).expect("serialize beta count tokens request");
    assert_eq!(body["model"], "claude-3-7-sonnet");
    assert_eq!(body["speed"], "standard");
    assert_eq!(body["context_management"], json!({}));
    assert!(body.get("max_tokens").is_none());
    assert!(body.get("params").is_none());
    assert!(body.get("betas").is_none());
}

#[test]
fn beta_message_response_deserializes_top_level_beta_fields() {
    let response: BetaMessageResponse = serde_json::from_value(json!({
        "id": "msg_123",
        "type": "message",
        "role": "assistant",
        "content": [{"type": "text", "text": "Hi"}],
        "model": "claude-3-7-sonnet",
        "stop_reason": "end_turn",
        "usage": {"input_tokens": 6, "output_tokens": 2},
        "container": {"id": "container_123"},
        "context_management": {"applied_edits": []}
    }))
    .expect("deserialize beta message response");

    assert_eq!(response.message.id, "msg_123");
    assert_eq!(response.message.usage.input_tokens, Some(6));
    assert!(matches!(response.container, Some(BetaTypedOrRaw::Typed(_))));
    assert!(matches!(
        response.context_management,
        Some(BetaTypedOrRaw::Typed(_))
    ));
}

#[test]
fn beta_message_stream_event_deserializes_message_delta_with_beta_stop_reason() {
    let fixture = json!({
        "type": "message_delta",
        "delta": {
            "container": {"id": "container_abc"},
            "stop_reason": "pause_turn",
            "stop_sequence": null
        },
        "usage": {
            "input_tokens": 10,
            "output_tokens": 3,
            "iterations": [
                {
                    "type": "message",
                    "input_tokens": 10,
                    "output_tokens": 3,
                    "cache_creation_input_tokens": 0,
                    "cache_read_input_tokens": 0
                }
            ],
            "server_tool_use": {
                "web_fetch_requests": 0,
                "web_search_requests": 1
            }
        },
        "context_management": {
            "applied_edits": [
                {
                    "type": "clear_tool_uses_20250919",
                    "cleared_input_tokens": 9,
                    "cleared_tool_uses": 1
                }
            ]
        }
    });

    let event: BetaMessageStreamEvent =
        serde_json::from_value(fixture.clone()).expect("deserialize beta message delta event");

    assert!(matches!(
        event,
        BetaMessageStreamEvent::MessageDelta {
            ref delta,
            usage: BetaMessageDeltaUsage {
                ref usage,
                iterations: Some(BetaTypedOrRaw::Typed(_)),
                server_tool_use: Some(BetaTypedOrRaw::Typed(_))
            },
            context_management: Some(BetaTypedOrRaw::Typed(_))
        } if delta.stop_reason == Some(BetaStopReason::PauseTurn)
            && matches!(delta.container, Some(BetaTypedOrRaw::Typed(_)))
            && delta.stop_sequence.is_none()
            && usage.input_tokens == Some(10)
            && usage.output_tokens == Some(3)
    ));

    let serialized = serde_json::to_value(event).expect("serialize beta message delta event");
    assert_eq!(serialized["type"], "message_delta");
    assert_eq!(
        serialized["delta"],
        json!({
            "container": {"id": "container_abc"},
            "stop_reason": "pause_turn"
        })
    );
    assert!(serialized["delta"].get("stop_sequence").is_none());
}

#[test]
fn beta_message_stream_event_deserializes_compaction_delta_as_raw_variant() {
    let event: BetaMessageStreamEvent = serde_json::from_value(json!({
        "type": "content_block_delta",
        "index": 0,
        "delta": {
            "type": "compaction_delta",
            "content": "compacted segment"
        }
    }))
    .expect("deserialize content_block_delta event");

    match event {
        BetaMessageStreamEvent::ContentBlockDelta { index, delta } => {
            assert_eq!(index, 0);
            let delta_json =
                serde_json::to_value(delta).expect("serialize content block delta after parse");
            assert_eq!(delta_json["type"], "compaction_delta");
            assert_eq!(delta_json["content"], "compacted segment");
        }
        other => panic!("unexpected event variant: {other:?}"),
    }
}

#[test]
fn beta_message_stream_envelope_supports_optional_beta_metadata() {
    let envelope: BetaMessageStreamEnvelope = serde_json::from_value(json!({
        "beta": "computer_use",
        "type": "message_stop"
    }))
    .expect("deserialize beta message stream envelope");

    assert!(matches!(
        envelope,
        BetaMessageStreamEnvelope {
            beta: Some(_),
            event: BetaMessageStreamEvent::MessageStop
        }
    ));
}

#[test]
fn beta_message_tokens_count_preserves_unknown_context_management_shape() {
    let count: BetaMessageTokensCount = serde_json::from_value(json!({
        "input_tokens": 42,
        "context_management": {"strategy": "retain"}
    }))
    .expect("deserialize beta message tokens count");

    assert!(matches!(
        count.context_management,
        Some(BetaTypedOrRaw::Raw(Value::Object(_)))
    ));

    let serialized = serde_json::to_value(count).expect("serialize beta message tokens count");
    assert_eq!(
        serialized,
        json!({
            "input_tokens": 42,
            "context_management": {"strategy": "retain"}
        })
    );
}

#[test]
fn beta_request_speed_and_stop_reason_round_trip_known_values() {
    let speed: BetaRequestSpeed =
        serde_json::from_value(json!("fast")).expect("deserialize known speed");
    let stop_reason: BetaStopReason =
        serde_json::from_value(json!("pause_turn")).expect("deserialize known stop reason");

    assert_eq!(speed, BetaRequestSpeed::Fast);
    assert_eq!(stop_reason, BetaStopReason::PauseTurn);

    let speed_json = serde_json::to_value(speed).expect("serialize known speed");
    let stop_reason_json = serde_json::to_value(stop_reason).expect("serialize known stop reason");

    assert_eq!(speed_json, Value::String("fast".to_owned()));
    assert_eq!(stop_reason_json, Value::String("pause_turn".to_owned()));
}
