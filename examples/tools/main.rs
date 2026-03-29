use anthropic_sdk::types::message::{
    ContentBlock, Message, MessageInput, MessageRequest, Role, Tool, ToolChoice,
};
use anthropic_sdk::types::model::Model;
use anthropic_sdk::util::new_tool_schema;
use anthropic_sdk::Client;
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    if !has_api_key() {
        print_api_key_guidance();
        return Ok(());
    }

    let client = Client::builder().build();

    let weather_tool = Tool {
        name: "get_weather".to_string(),
        description: Some("Get weather for a city".to_string()),
        input_schema: new_tool_schema(
            "Inputs for weather lookups",
            json!({
                "city": {"type": "string"},
                "unit": {"type": "string", "enum": ["c", "f"]}
            }),
            &["city"],
        ),
        eager_input_streaming: None,
        defer_loading: None,
        strict: None,
        r#type: None,
        allowed_callers: vec![],
        input_examples: vec![],
        cache_control: None,
    };

    let request = MessageRequest {
        model: selected_model(),
        max_tokens: 256,
        messages: vec![MessageInput {
            role: Role::User,
            content: vec![ContentBlock::Text {
                text: "What is the weather in Austin in Fahrenheit?".to_string(),
                citations: vec![],
                cache_control: None,
            }],
        }],
        tools: vec![weather_tool],
        tool_choice: Some(ToolChoice::Auto {
            disable_parallel_tool_use: None,
        }),
        ..Default::default()
    };

    let response: Message = client.messages.create(&request).await?;

    for block in response.content {
        match block {
            ContentBlock::ToolUse { id, name, input } => {
                println!("tool call id={id} name={name} input={input}");
            }
            ContentBlock::Text { text, .. } => {
                println!("assistant: {text}");
            }
            _ => {}
        }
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
