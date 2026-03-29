use anthropic_sdk::types::message::{
    ContentBlock, Message, MessageInput, MessageRequest, Role, Tool, ToolChoice,
};
use anthropic_sdk::types::model::Model;
use anthropic_sdk::util::new_tool_schema;
use anthropic_sdk::Client;
use serde::Deserialize;
use serde_json::json;

#[derive(Debug, Deserialize)]
struct ReviewSummary {
    sentiment: String,
    confidence: f32,
    short_summary: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    if !has_api_key() {
        print_api_key_guidance();
        return Ok(());
    }

    let client = Client::builder().build();
    let tool_name = "emit_review_summary";

    let request = MessageRequest {
        model: selected_model(),
        max_tokens: 256,
        messages: vec![MessageInput {
            role: Role::User,
            content: vec![ContentBlock::Text {
                text:
                    "Summarize this review: 'Fast shipping, sturdy build, battery life is average.'"
                        .to_string(),
                citations: vec![],
                cache_control: None,
            }],
        }],
        tools: vec![Tool {
            name: tool_name.to_string(),
            description: Some("Emit a validated review summary object".to_string()),
            input_schema: new_tool_schema(
                "Structured review summary",
                json!({
                    "sentiment": {"type": "string", "enum": ["positive", "neutral", "negative"]},
                    "confidence": {"type": "number", "minimum": 0.0, "maximum": 1.0},
                    "short_summary": {"type": "string"}
                }),
                &["sentiment", "confidence", "short_summary"],
            ),
            eager_input_streaming: None,
            defer_loading: None,
            strict: None,
            r#type: None,
            allowed_callers: vec![],
            input_examples: vec![],
            cache_control: None,
        }],
        tool_choice: Some(ToolChoice::Tool {
            name: tool_name.to_string(),
            disable_parallel_tool_use: Some(true),
        }),
        ..Default::default()
    };

    let response: Message = client.messages.create(&request).await?;

    let maybe_structured = response.content.iter().find_map(|block| match block {
        ContentBlock::ToolUse { name, input, .. } if name == tool_name => Some(input.clone()),
        _ => None,
    });

    if let Some(payload) = maybe_structured {
        match serde_json::from_value::<ReviewSummary>(payload) {
            Ok(summary) => {
                println!("sentiment: {}", summary.sentiment);
                println!("confidence: {:.2}", summary.confidence);
                println!("summary: {}", summary.short_summary);
            }
            Err(err) => eprintln!("tool output did not match schema: {err}"),
        }
    } else {
        println!("no tool payload returned; inspect the full response for details");
    }

    Ok(())
}

fn has_api_key() -> bool {
    std::env::var("ANTHROPIC_API_KEY")
        .ok()
        .map(|v| !v.trim().is_empty())
        .unwrap_or(false)
}

fn print_api_key_guidance() {
    println!("Set ANTHROPIC_API_KEY to run this example.");
    println!("Example: export ANTHROPIC_API_KEY=your-key");
}

fn selected_model() -> Model {
    std::env::var("ANTHROPIC_MODEL")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .map(Model::from)
        .unwrap_or(Model::Claude4Sonnet)
}
