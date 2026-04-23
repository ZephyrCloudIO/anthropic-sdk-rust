use anthropic_sdk::types::message::{
    BashCodeExecutionToolResultContent, CacheControl, CacheControlTtl,
    CodeExecutionToolResultContent, ContentBlock, ContentBlockDelta, JsonOutputFormat, Message,
    MessageCountTokensRequest, MessageInput, MessageRequest, MessageServiceTier,
    MessageStreamEvent, OutputConfig, OutputConfigEffort, Role, SystemPrompt, TextCitation,
    ThinkingConfig, ThinkingDisplay, Tool, ToolChoice, ToolSearchToolResultContent,
    WebSearchToolResultContent,
};
use anthropic_sdk::types::shared::{ErrorBody, StopReason};
use serde_json::{json, Value};

#[test]
fn message_input_content_supports_string_shorthand_round_trip() {
    let input: MessageInput = serde_json::from_value(json!({
        "role": "user",
        "content": "Hello, Claude"
    }))
    .expect("deserialize message input");

    assert_eq!(input.role, Role::User);
    assert!(matches!(
        input.content.as_slice(),
        [ContentBlock::Text {
            text,
            citations,
            cache_control
        }] if text == "Hello, Claude" && citations.is_empty() && cache_control.is_none()
    ));

    let serialized = serde_json::to_value(&input).expect("serialize message input");
    assert_eq!(
        serialized,
        json!({
            "role": "user",
            "content": "Hello, Claude"
        })
    );
}

#[test]
fn message_request_serializes_extended_go_optional_fields_and_unions() {
    let request = MessageRequest {
        model: "claude-opus-4-6".into(),
        max_tokens: 1024,
        messages: vec![MessageInput {
            role: Role::User,
            content: vec![ContentBlock::Text {
                text: "x".to_owned(),
                citations: vec![TextCitation::CharLocation {
                    cited_text: "x".to_owned(),
                    document_index: 0,
                    document_title: Some("Doc".to_owned()),
                    start_char_index: 0,
                    end_char_index: 1,
                    file_id: None,
                }],
                cache_control: Some(CacheControl {
                    kind: "ephemeral".to_owned(),
                    ttl: Some(CacheControlTtl::Ttl5m),
                }),
            }],
        }],
        container: Some(serde_json::Value::String("container".to_owned())),
        inference_geo: Some("us".to_owned()),
        cache_control: Some(CacheControl {
            kind: "ephemeral".to_owned(),
            ttl: Some(CacheControlTtl::Ttl5m),
        }),
        output_config: Some(OutputConfig {
            effort: Some(OutputConfigEffort::Low),
            format: Some(JsonOutputFormat {
                schema: Some(json!({"foo": "bar"})),
                ..Default::default()
            }),
            task_budget: None,
        }),
        service_tier: Some(MessageServiceTier::Auto),
        system: Some(SystemPrompt::Blocks(vec![ContentBlock::Text {
            text: "Today's date is 2024-06-01.".to_owned(),
            citations: vec![],
            cache_control: None,
        }])),
        thinking: Some(ThinkingConfig::Adaptive {
            display: Some(ThinkingDisplay::Summarized),
        }),
        tool_choice: Some(ToolChoice::Any {
            disable_parallel_tool_use: Some(true),
        }),
        tools: vec![Tool {
            name: "name".to_owned(),
            description: Some("Get weather".to_owned()),
            input_schema: json!({
                "type": "object",
                "properties": {"location": {"type": "string"}},
                "required": ["location"]
            }),
            eager_input_streaming: Some(true),
            defer_loading: Some(true),
            strict: Some(true),
            r#type: Some("custom".to_owned()),
            allowed_callers: vec!["direct".to_owned()],
            input_examples: vec![json!({"location": "NYC"})],
            cache_control: Some(CacheControl {
                kind: "ephemeral".to_owned(),
                ttl: Some(CacheControlTtl::Ttl1h),
            }),
            ..Default::default()
        }],
        stop_sequences: vec!["string".to_owned()],
        ..Default::default()
    };

    let body = serde_json::to_value(&request).expect("serialize message request");

    assert_eq!(body["container"], "container");
    assert_eq!(body["inference_geo"], "us");
    assert_eq!(body["cache_control"]["type"], "ephemeral");
    assert_eq!(body["cache_control"]["ttl"], "5m");
    assert_eq!(body["output_config"]["effort"], "low");
    assert_eq!(
        body["output_config"]["format"]["schema"],
        json!({"foo": "bar"})
    );
    assert_eq!(body["service_tier"], "auto");
    assert_eq!(body["thinking"]["type"], "adaptive");
    assert_eq!(body["thinking"]["display"], "summarized");
    assert_eq!(body["tool_choice"]["type"], "any");
    assert_eq!(body["tool_choice"]["disable_parallel_tool_use"], true);
    assert_eq!(body["tools"][0]["allowed_callers"], json!(["direct"]));
    assert_eq!(body["tools"][0]["eager_input_streaming"], true);
}

#[test]
fn message_count_tokens_request_serializes_count_shape_without_max_tokens() {
    let request = MessageCountTokensRequest {
        model: "claude-sonnet-4-6".into(),
        messages: vec![MessageInput {
            role: Role::User,
            content: vec![ContentBlock::Text {
                text: "Count me".to_owned(),
                citations: vec![],
                cache_control: None,
            }],
        }],
        system: Some(SystemPrompt::Text("sys".to_owned())),
        tool_choice: Some(ToolChoice::None),
        ..Default::default()
    };

    let body = serde_json::to_value(&request).expect("serialize count tokens request");
    assert!(body.get("max_tokens").is_none());
    assert_eq!(body["system"], "sys");
    assert_eq!(body["tool_choice"], json!({"type": "none"}));
}

#[test]
fn content_block_delta_supports_signature_and_citations_variants() {
    let citations_delta: ContentBlockDelta = serde_json::from_value(json!({
        "type": "citations_delta",
        "citation": {
            "type": "char_location",
            "cited_text": "1 + 1 = 2",
            "document_index": 0,
            "document_title": "Math Facts",
            "start_char_index": 10,
            "end_char_index": 19
        }
    }))
    .expect("deserialize citations delta");

    assert!(matches!(
        citations_delta,
        ContentBlockDelta::CitationsDelta {
            citation: TextCitation::CharLocation { .. }
        }
    ));

    let signature_delta: ContentBlockDelta = serde_json::from_value(json!({
        "type": "signature_delta",
        "signature": "sig_123"
    }))
    .expect("deserialize signature delta");

    assert!(matches!(
        signature_delta,
        ContentBlockDelta::SignatureDelta { signature } if signature == "sig_123"
    ));
}

#[test]
fn tool_result_content_supports_string_shorthand() {
    let block: ContentBlock = serde_json::from_value(json!({
        "type": "tool_result",
        "tool_use_id": "toolu_123",
        "content": "ok"
    }))
    .expect("deserialize tool result");

    assert!(matches!(
        block,
        ContentBlock::ToolResult { ref content, .. } if matches!(
            content.as_slice(),
            [ContentBlock::Text { text, citations, cache_control }]
                if text == "ok" && citations.is_empty() && cache_control.is_none()
        )
    ));

    let serialized: Value = serde_json::to_value(&block).expect("serialize tool result");
    assert_eq!(serialized["content"], "ok");
}

#[test]
fn stop_reason_supports_pause_turn_and_unknown_strings() {
    let pause_turn: StopReason =
        serde_json::from_value(json!("pause_turn")).expect("deserialize pause_turn");
    assert_eq!(pause_turn, StopReason::PauseTurn);

    let unknown: StopReason =
        serde_json::from_value(json!("model_defined_reason")).expect("deserialize unknown reason");
    assert_eq!(
        unknown,
        StopReason::Other("model_defined_reason".to_owned())
    );

    let serialized = serde_json::to_value(&unknown).expect("serialize unknown reason");
    assert_eq!(serialized, json!("model_defined_reason"));
}

#[test]
fn message_decodes_go_compatible_tool_result_and_usage_shapes() {
    let message: Message = serde_json::from_value(json!({
        "id": "msg_01",
        "type": "message",
        "role": "assistant",
        "content": [
            {
                "type": "web_search_tool_result",
                "tool_use_id": "toolu_search",
                "content": [
                    {
                        "title": "Anthropic",
                        "url": "https://www.anthropic.com"
                    }
                ]
            },
            {
                "type": "container_upload",
                "file_id": "file_123"
            },
            {
                "type": "tool_search_tool_result",
                "tool_use_id": "toolu_tool_search",
                "content": {
                    "type": "tool_search_tool_result_error",
                    "error_code": "tool_not_found"
                }
            }
        ],
        "model": "claude-sonnet-4-6",
        "stop_reason": "pause_turn",
        "stop_sequence": null,
        "usage": {
            "input_tokens": 10,
            "output_tokens": 12,
            "cache_creation_input_tokens": 2,
            "cache_read_input_tokens": 1,
            "cache_creation": {
                "ephemeral_5m_input_tokens": 1,
                "ephemeral_1h_input_tokens": 1
            },
            "inference_geo": "us",
            "server_tool_use": {
                "web_fetch_requests": 0,
                "web_search_requests": 1
            },
            "service_tier": "priority"
        }
    }))
    .expect("deserialize go-compatible message fixture");

    assert!(matches!(message.stop_reason, Some(StopReason::PauseTurn)));
    assert!(matches!(
        message.content.as_slice(),
        [
            ContentBlock::WebSearchToolResult { tool_use_id, .. },
            ContentBlock::ContainerUpload { file_id },
            ContentBlock::ToolSearchToolResult {
                tool_use_id: tool_search_tool_use_id,
                ..
            }
        ] if tool_use_id == "toolu_search"
            && file_id == "file_123"
            && tool_search_tool_use_id == "toolu_tool_search"
    ));
    assert_eq!(message.usage.inference_geo.as_deref(), Some("us"));
    assert!(message.usage.cache_creation.is_some());
    assert!(message.usage.server_tool_use.is_some());
}

#[test]
fn message_round_trips_go_content_block_tool_result_variants() {
    let fixture = json!({
        "id": "msg_round_trip",
        "type": "message",
        "role": "assistant",
        "content": [
            {
                "type": "web_search_tool_result",
                "tool_use_id": "toolu_search",
                "content": [
                    {
                        "title": "Anthropic",
                        "url": "https://www.anthropic.com",
                        "encrypted_content": "enc_1"
                    }
                ]
            },
            {
                "type": "code_execution_tool_result",
                "tool_use_id": "toolu_code",
                "content": {
                    "type": "code_execution_result",
                    "content": [{"type": "code_execution_output", "file_id": "file_1"}],
                    "return_code": 0,
                    "stderr": "",
                    "stdout": "ok"
                }
            },
            {
                "type": "bash_code_execution_tool_result",
                "tool_use_id": "toolu_bash",
                "content": {
                    "type": "bash_code_execution_result",
                    "content": [{"type": "bash_code_execution_output", "file_id": "file_2"}],
                    "return_code": 0,
                    "stderr": "",
                    "stdout": "done"
                }
            },
            {
                "type": "tool_search_tool_result",
                "tool_use_id": "toolu_tool_search",
                "content": {
                    "type": "tool_search_tool_search_result",
                    "tool_references": [
                        {
                            "type": "tool_reference",
                            "tool_name": "weather"
                        }
                    ]
                }
            }
        ],
        "model": "claude-sonnet-4-6",
        "stop_reason": "end_turn",
        "stop_sequence": null,
        "usage": {
            "input_tokens": 10,
            "output_tokens": 8
        }
    });

    let parsed: Message =
        serde_json::from_value(fixture.clone()).expect("deserialize content block fixture");

    assert!(matches!(
        parsed.content.as_slice(),
        [
            ContentBlock::WebSearchToolResult {
                content: WebSearchToolResultContent::Results(_),
                ..
            },
            ContentBlock::CodeExecutionToolResult {
                content: CodeExecutionToolResultContent::Result(_),
                ..
            },
            ContentBlock::BashCodeExecutionToolResult {
                content: BashCodeExecutionToolResultContent::Result(_),
                ..
            },
            ContentBlock::ToolSearchToolResult {
                content: ToolSearchToolResultContent::SearchResult(_),
                ..
            }
        ]
    ));

    let serialized = serde_json::to_value(parsed).expect("serialize content block fixture");
    assert_eq!(serialized["id"], "msg_round_trip");
    assert_eq!(serialized["type"], "message");
    assert_eq!(serialized["model"], "claude-sonnet-4-6");
    assert_eq!(serialized["stop_reason"], "end_turn");
    assert!(serialized.get("stop_sequence").is_none());
    assert_eq!(serialized["content"], fixture["content"]);
}

#[test]
fn message_stream_event_round_trips_go_content_block_start_fixture() {
    let fixture = json!({
        "type": "content_block_start",
        "index": 2,
        "content_block": {
            "type": "web_search_tool_result",
            "tool_use_id": "toolu_search",
            "content": {
                "type": "web_search_tool_result_error",
                "error_code": "too_many_requests"
            }
        }
    });

    let event: MessageStreamEvent =
        serde_json::from_value(fixture.clone()).expect("deserialize message stream event");

    assert!(matches!(
        event,
        MessageStreamEvent::ContentBlockStart {
            index: 2,
            content_block: ContentBlock::WebSearchToolResult {
                content: WebSearchToolResultContent::Error(_),
                ..
            }
        }
    ));

    let serialized = serde_json::to_value(event).expect("serialize message stream event");
    assert_eq!(serialized, fixture);
}

#[test]
fn tagged_unions_fall_back_to_unknown_variant_for_forward_compatibility() {
    let block: ContentBlock = serde_json::from_value(json!({
        "type": "future_block_kind",
        "any": "value"
    }))
    .expect("deserialize unknown content block");
    assert!(matches!(block, ContentBlock::Unknown));

    let delta: ContentBlockDelta = serde_json::from_value(json!({
        "type": "future_delta_kind",
        "payload": 123
    }))
    .expect("deserialize unknown content block delta");
    assert!(matches!(delta, ContentBlockDelta::Unknown));

    let event: MessageStreamEvent = serde_json::from_value(json!({
        "type": "future_event_kind",
        "payload": true
    }))
    .expect("deserialize unknown stream event");
    assert!(matches!(event, MessageStreamEvent::Unknown));
}

#[test]
fn error_body_decodes_go_error_response_shape() {
    let body: ErrorBody = serde_json::from_value(json!({
        "type": "error",
        "request_id": "req_123",
        "error": {
            "type": "invalid_request_error",
            "message": "bad request"
        }
    }))
    .expect("deserialize go error response shape");

    assert_eq!(body.r#type.as_deref(), Some("error"));
    assert_eq!(body.request_id.as_deref(), Some("req_123"));
    assert_eq!(body.error.kind, "invalid_request_error");
    assert_eq!(body.error.message, "bad request");
}
