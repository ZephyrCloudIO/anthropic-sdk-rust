use anthropic_sdk::streaming::SseAdapter;
use anthropic_sdk::types::message::{
    ContentBlock, ContentBlockDelta, MessageInput, MessageRequest, MessageStreamEvent, Role, Tool,
};
use anthropic_sdk::types::model::Model;
use anthropic_sdk::util::new_tool_schema;
use anthropic_sdk::Client;
use futures::{stream, StreamExt};
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    if !has_api_key() {
        print_api_key_guidance();
        return Ok(());
    }

    let client = Client::builder().build();

    let request = MessageRequest {
        model: selected_model(),
        max_tokens: 256,
        messages: vec![MessageInput {
            role: Role::User,
            content: vec![ContentBlock::Text {
                text: "Call a tool to convert 23 Celsius to Fahrenheit.".to_string(),
                citations: vec![],
                cache_control: None,
            }],
        }],
        tools: vec![Tool {
            name: "convert_temperature".to_string(),
            description: Some("Convert between celsius and fahrenheit".to_string()),
            input_schema: new_tool_schema(
                "Convert temperatures",
                json!({
                    "value": {"type": "number"},
                    "from": {"type": "string", "enum": ["c", "f"]},
                    "to": {"type": "string", "enum": ["c", "f"]}
                }),
                &["value", "from", "to"],
            ),
            eager_input_streaming: None,
            defer_loading: None,
            strict: None,
            r#type: None,
            allowed_callers: vec![],
            input_examples: vec![],
            cache_control: None,
        }],
        ..Default::default()
    };

    let response = client.messages.create_streaming(&request).await?;
    let payload = response.text().await?;
    let lines = payload
        .lines()
        .map(|line| Ok::<String, String>(line.to_string()))
        .collect::<Vec<_>>();

    let mut events = SseAdapter::new(stream::iter(lines)).into_json::<MessageStreamEvent>();
    while let Some(event) = events.next().await {
        match event {
            Ok(MessageStreamEvent::ContentBlockDelta {
                delta: ContentBlockDelta::TextDelta { text },
                ..
            }) => print!("{text}"),
            Ok(MessageStreamEvent::ContentBlockDelta {
                delta: ContentBlockDelta::InputJsonDelta { partial_json },
                ..
            }) => println!("tool input delta: {partial_json}"),
            Ok(MessageStreamEvent::MessageStop) => println!("\nstream complete"),
            Ok(_) => {}
            Err(err) => eprintln!("stream parse error: {err}"),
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
