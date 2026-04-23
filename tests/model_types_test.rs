use anthropic_sdk::types::model::{ModelInfo, ModelListResponse, ModelObjectType};
use serde_json::json;

#[test]
fn model_info_deserializes_go_capabilities_shape() {
    let model: ModelInfo = serde_json::from_value(json!({
        "id": "claude-sonnet-4-6",
        "type": "model",
        "created_at": "2026-01-01T00:00:00Z",
        "display_name": "Claude Sonnet 4.6",
        "max_input_tokens": 200000,
        "max_tokens": 64000,
        "capabilities": {
            "batch": {"supported": true},
            "citations": {"supported": true},
            "code_execution": {"supported": true},
            "context_management": {
                "supported": true,
                "clear_tool_uses_20250919": {"supported": true},
                "clear_thinking_20251015": {"supported": false},
                "compact_20260112": {"supported": true}
            },
            "effort": {
                "supported": true,
                "low": {"supported": true},
                "medium": {"supported": true},
                "high": {"supported": true},
                "max": {"supported": false},
                "xhigh": {"supported": true}
            },
            "image_input": {"supported": true},
            "pdf_input": {"supported": true},
            "structured_outputs": {"supported": true},
            "thinking": {
                "supported": true,
                "types": {
                    "adaptive": {"supported": true},
                    "enabled": {"supported": true}
                }
            }
        }
    }))
    .expect("deserialize model info");

    assert_eq!(model.id, "claude-sonnet-4-6");
    assert_eq!(model.object, ModelObjectType::Model);
    assert_eq!(model.max_input_tokens, 200000);
    assert_eq!(model.max_tokens, 64000);
    assert!(model.capabilities.batch.supported);
    assert!(model.capabilities.context_management.supported);
    assert!(
        !model
            .capabilities
            .context_management
            .clear_thinking_20251015
            .supported
    );
    assert!(model.capabilities.effort.medium.supported);
    assert!(model.capabilities.effort.xhigh.supported);
    assert!(model.capabilities.thinking.types.adaptive.supported);
}

#[test]
fn model_info_round_trips_and_preserves_unknown_fields() {
    let payload = json!({
        "id": "claude-next",
        "type": "future_model_kind",
        "created_at": "2026-02-01T12:00:00Z",
        "display_name": "Claude Next",
        "max_input_tokens": 123456,
        "max_tokens": 9999,
        "capabilities": {
            "batch": {"supported": true, "tier": "premium"},
            "citations": {"supported": false},
            "code_execution": {"supported": false},
            "context_management": {
                "supported": true,
                "clear_tool_uses_20250919": {"supported": true},
                "clear_thinking_20251015": {"supported": true},
                "compact_20260112": {"supported": true},
                "custom_context_flag": "x"
            },
            "effort": {
                "supported": true,
                "low": {"supported": true},
                "medium": {"supported": true},
                "high": {"supported": true},
                "max": {"supported": true},
                "xhigh": {"supported": true}
            },
            "image_input": {"supported": true},
            "pdf_input": {"supported": true},
            "structured_outputs": {"supported": true},
            "thinking": {
                "supported": true,
                "types": {
                    "adaptive": {"supported": true},
                    "enabled": {"supported": false}
                }
            },
            "new_capability": {"supported": true}
        },
        "provider": "anthropic"
    });

    let model: ModelInfo = serde_json::from_value(payload.clone()).expect("deserialize model info");
    assert_eq!(
        model.object,
        ModelObjectType::Other("future_model_kind".to_owned())
    );
    assert_eq!(
        model.capabilities.batch.extra.get("tier"),
        Some(&json!("premium"))
    );
    assert_eq!(
        model
            .capabilities
            .context_management
            .extra
            .get("custom_context_flag"),
        Some(&json!("x"))
    );
    assert_eq!(
        model.capabilities.extra.get("new_capability"),
        Some(&json!({"supported": true}))
    );
    assert_eq!(model.extra.get("provider"), Some(&json!("anthropic")));

    let serialized = serde_json::to_value(&model).expect("serialize model info");
    assert_eq!(serialized, payload);
}

#[test]
fn model_list_response_deserializes_go_list_shape() {
    let list: ModelListResponse = serde_json::from_value(json!({
        "data": [
            {
                "id": "claude-opus-4-6",
                "type": "model",
                "created_at": "2026-02-12T00:00:00Z",
                "display_name": "Claude Opus 4.6",
                "max_input_tokens": 200000,
                "max_tokens": 64000,
                "capabilities": {
                    "batch": {"supported": true},
                    "citations": {"supported": true},
                    "code_execution": {"supported": true},
                    "context_management": {
                        "supported": true,
                        "clear_tool_uses_20250919": {"supported": true},
                        "clear_thinking_20251015": {"supported": true},
                        "compact_20260112": {"supported": true}
                    },
                    "effort": {
                        "supported": true,
                        "low": {"supported": true},
                        "medium": {"supported": true},
                        "high": {"supported": true},
                        "max": {"supported": true}
                    },
                    "image_input": {"supported": true},
                    "pdf_input": {"supported": true},
                    "structured_outputs": {"supported": true},
                    "thinking": {
                        "supported": true,
                        "types": {
                            "adaptive": {"supported": true},
                            "enabled": {"supported": true}
                        }
                    }
                }
            }
        ],
        "has_more": false,
        "first_id": "claude-opus-4-6",
        "last_id": "claude-opus-4-6"
    }))
    .expect("deserialize model list response");

    assert_eq!(list.data.len(), 1);
    assert_eq!(list.first_id.as_deref(), Some("claude-opus-4-6"));
    assert_eq!(list.last_id.as_deref(), Some("claude-opus-4-6"));
    assert_eq!(list.has_more, Some(false));
    assert_eq!(list.data[0].object, ModelObjectType::Model);
}
