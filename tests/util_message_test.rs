use anthropic_sdk::types::message::{
    ContentBlock, ContentBlockDelta, Message, MessageDelta, MessageInput, MessageStreamEvent, Role,
    TextCitation, WebSearchToolResultContent,
};
use anthropic_sdk::types::shared::{StopReason, Usage};
use anthropic_sdk::util::message::{MessageAccumulator, MessageAccumulatorError};
use serde_json::json;

fn base_message() -> Message {
    Message {
        id: "msg_123".to_owned(),
        object: "message".to_owned(),
        role: Role::Assistant,
        content: Vec::new(),
        model: "claude-sonnet-4-5".into(),
        stop_reason: None,
        stop_sequence: None,
        stop_details: None,
        usage: Usage::default(),
        container: None,
    }
}

#[test]
fn accumulate_merges_stream_content_and_metadata() {
    let mut accumulator = MessageAccumulator::new();
    let events = vec![
        MessageStreamEvent::MessageStart {
            message: base_message(),
        },
        MessageStreamEvent::ContentBlockStart {
            index: 0,
            content_block: ContentBlock::Text {
                text: "This ".to_owned(),
                citations: vec![],
                cache_control: None,
            },
        },
        MessageStreamEvent::ContentBlockDelta {
            index: 999,
            delta: ContentBlockDelta::TextDelta {
                text: "is text".to_owned(),
            },
        },
        MessageStreamEvent::ContentBlockDelta {
            index: 999,
            delta: ContentBlockDelta::CitationsDelta {
                citation: TextCitation::CharLocation {
                    cited_text: "This is text".to_owned(),
                    document_index: 0,
                    document_title: Some("Doc".to_owned()),
                    start_char_index: 0,
                    end_char_index: 12,
                    file_id: None,
                },
            },
        },
        MessageStreamEvent::ContentBlockStop { index: 0 },
        MessageStreamEvent::ContentBlockStart {
            index: 1,
            content_block: ContentBlock::Thinking {
                thinking: "Let me think".to_owned(),
                signature: None,
            },
        },
        MessageStreamEvent::ContentBlockDelta {
            index: 1,
            delta: ContentBlockDelta::ThinkingDelta {
                thinking: " more".to_owned(),
            },
        },
        MessageStreamEvent::ContentBlockDelta {
            index: 1,
            delta: ContentBlockDelta::SignatureDelta {
                signature: "sig_1".to_owned(),
            },
        },
        MessageStreamEvent::ContentBlockStop { index: 1 },
        MessageStreamEvent::ContentBlockStart {
            index: 2,
            content_block: ContentBlock::ToolUse {
                id: "toolu_123".to_owned(),
                name: "get_weather".to_owned(),
                input: json!({}),
                caller: None,
            },
        },
        MessageStreamEvent::ContentBlockDelta {
            index: 2,
            delta: ContentBlockDelta::InputJsonDelta {
                partial_json: "{\"city\": ".to_owned(),
            },
        },
        MessageStreamEvent::ContentBlockDelta {
            index: 2,
            delta: ContentBlockDelta::InputJsonDelta {
                partial_json: "\"NYC\"}".to_owned(),
            },
        },
        MessageStreamEvent::ContentBlockStop { index: 2 },
        MessageStreamEvent::MessageDelta {
            delta: MessageDelta {
                stop_reason: Some(StopReason::ToolUse),
                stop_sequence: Some("END".to_owned()),
                stop_details: None,
                container: None,
            },
            usage: Usage {
                output_tokens: Some(42),
                ..Usage::default()
            },
        },
        MessageStreamEvent::MessageStop,
    ];

    for event in events {
        accumulator
            .accumulate(event)
            .expect("stream event should accumulate");
    }

    let message = accumulator
        .message()
        .expect("message should be present after message_start");
    assert_eq!(message.stop_reason, Some(StopReason::ToolUse));
    assert_eq!(message.stop_sequence.as_deref(), Some("END"));
    assert_eq!(message.usage.output_tokens, Some(42));

    assert!(matches!(
        message.content.as_slice(),
        [
            ContentBlock::Text { text, citations, .. },
            ContentBlock::Thinking { thinking, signature },
            ContentBlock::ToolUse { id, name, input, .. },
        ] if text == "This is text"
            && citations.len() == 1
            && thinking == "Let me think more"
            && signature.as_deref() == Some("sig_1")
            && id == "toolu_123"
            && name == "get_weather"
            && *input == json!({"city": "NYC"})
    ));

    let param = accumulator
        .to_param()
        .expect("param conversion should succeed");
    assert_eq!(
        param,
        MessageInput {
            role: Role::Assistant,
            content: message.content.clone(),
        }
    );
}

#[test]
fn accumulate_keeps_empty_tool_input_when_delta_is_empty() {
    let mut accumulator = MessageAccumulator::new();

    accumulator
        .accumulate(MessageStreamEvent::MessageStart {
            message: base_message(),
        })
        .expect("message_start");
    accumulator
        .accumulate(MessageStreamEvent::ContentBlockStart {
            index: 0,
            content_block: ContentBlock::ToolUse {
                id: "toolu_1".to_owned(),
                name: "noop".to_owned(),
                input: json!({}),
                caller: None,
            },
        })
        .expect("content_block_start");
    accumulator
        .accumulate(MessageStreamEvent::ContentBlockDelta {
            index: 0,
            delta: ContentBlockDelta::InputJsonDelta {
                partial_json: String::new(),
            },
        })
        .expect("empty input_json_delta");
    accumulator
        .accumulate(MessageStreamEvent::ContentBlockStop { index: 0 })
        .expect("content_block_stop");
    accumulator
        .accumulate(MessageStreamEvent::MessageStop)
        .expect("message_stop");

    let message = accumulator.message().expect("accumulated message");
    assert!(matches!(
        message.content.as_slice(),
        [ContentBlock::ToolUse { input, .. }] if *input == json!({})
    ));
}

#[test]
fn accumulate_errors_when_delta_arrives_without_content_block() {
    let mut accumulator = MessageAccumulator::new();
    accumulator
        .accumulate(MessageStreamEvent::MessageStart {
            message: base_message(),
        })
        .expect("message_start");

    let error = accumulator
        .accumulate(MessageStreamEvent::ContentBlockDelta {
            index: 0,
            delta: ContentBlockDelta::TextDelta {
                text: "orphan".to_owned(),
            },
        })
        .expect_err("delta without content block should fail");

    assert!(matches!(
        error,
        MessageAccumulatorError::MissingContentBlock {
            event_type: "content_block_delta"
        }
    ));
}

#[test]
fn content_block_to_param_preserves_web_search_result_payload() {
    let block = ContentBlock::WebSearchToolResult {
        tool_use_id: "toolu_2".to_owned(),
        content: WebSearchToolResultContent::Raw(json!([{
            "type": "web_search_result",
            "title": "Test Web Title",
            "url": "https://test.com",
            "encrypted_content": "abc123",
            "page_age": "1 day ago"
        }])),
        caller: None,
    };

    let param = block.to_param();
    assert!(matches!(
        param,
        ContentBlock::WebSearchToolResult { ref content, .. }
            if matches!(content, WebSearchToolResultContent::Raw(raw)
                if raw.as_array().map_or(0, Vec::len) == 1
                    && raw[0]["title"] == "Test Web Title")
    ));
}
