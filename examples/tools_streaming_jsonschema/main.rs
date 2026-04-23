use anthropic_sdk::streaming::SseAdapter;
use anthropic_sdk::types::message::{
    ContentBlock, ContentBlockDelta, MessageInput, MessageRequest, MessageStreamEvent, Role, Tool,
};
use anthropic_sdk::types::model::Model;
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

    // Define tools using raw JSON schemas (not struct-derived).

    let get_coordinates_tool = Tool {
        name: "get_coordinates".to_string(),
        description: Some(
            "Accepts a place as an address, then returns the latitude and longitude coordinates."
                .to_string(),
        ),
        input_schema: json!({
            "type": "object",
            "properties": {
                "location": {
                    "type": "string",
                    "description": "The location to look up."
                }
            },
            "required": ["location"]
        }),
        ..Default::default()
    };

    let get_temperature_unit_tool = Tool {
        name: "get_temperature_unit".to_string(),
        description: None,
        input_schema: json!({
            "type": "object",
            "properties": {
                "country": {
                    "type": "string",
                    "description": "The country"
                }
            },
            "required": ["country"]
        }),
        ..Default::default()
    };

    let get_weather_tool = Tool {
        name: "get_weather".to_string(),
        description: Some("Get the weather at a specific location".to_string()),
        input_schema: json!({
            "type": "object",
            "properties": {
                "lat": {
                    "type": "number",
                    "description": "The latitude of the location to check weather."
                },
                "long": {
                    "type": "number",
                    "description": "The longitude of the location to check weather."
                },
                "unit": {
                    "type": "string",
                    "description": "Unit for the output"
                }
            },
            "required": ["lat", "long", "unit"]
        }),
        ..Default::default()
    };

    let content = "What is the weather in San Francisco, CA?";
    println!("[user]: {content}");

    let mut messages = vec![MessageInput {
        role: Role::User,
        content: vec![ContentBlock::Text {
            text: content.to_string(),
            citations: vec![],
            cache_control: None,
        }],
    }];

    let tools = vec![
        get_coordinates_tool,
        get_temperature_unit_tool,
        get_weather_tool,
    ];

    loop {
        let request = MessageRequest {
            model: selected_model(),
            max_tokens: 1024,
            messages: messages.clone(),
            tools: tools.clone(),
            ..Default::default()
        };

        let response = client.messages.create_streaming(&request).await?;
        let payload = response.text().await?;
        let lines = payload
            .lines()
            .map(|line| Ok::<String, String>(line.to_string()))
            .collect::<Vec<_>>();

        let mut events = SseAdapter::new(stream::iter(lines)).into_json::<MessageStreamEvent>();

        // Collect the assistant response content blocks from stream events.
        let mut assistant_blocks: Vec<ContentBlock> = Vec::new();
        let mut current_tool_name = String::new();
        let mut current_tool_id = String::new();
        let mut current_tool_json = String::new();
        let mut current_text = String::new();

        print!("[assistant]: ");

        while let Some(event) = events.next().await {
            match event {
                Ok(MessageStreamEvent::ContentBlockStart {
                    content_block: ContentBlock::ToolUse { id, name, .. },
                    ..
                }) => {
                    current_tool_id = id;
                    current_tool_name = name.clone();
                    current_tool_json.clear();
                    print!("{name}: ");
                }
                Ok(MessageStreamEvent::ContentBlockStart {
                    content_block: ContentBlock::Text { .. },
                    ..
                }) => {
                    current_text.clear();
                }
                Ok(MessageStreamEvent::ContentBlockDelta {
                    delta: ContentBlockDelta::TextDelta { text },
                    ..
                }) => {
                    print!("{text}");
                    current_text.push_str(&text);
                }
                Ok(MessageStreamEvent::ContentBlockDelta {
                    delta: ContentBlockDelta::InputJsonDelta { partial_json },
                    ..
                }) => {
                    print!("{partial_json}");
                    current_tool_json.push_str(&partial_json);
                }
                Ok(MessageStreamEvent::ContentBlockStop { .. }) => {
                    if !current_tool_name.is_empty() {
                        let input: serde_json::Value =
                            serde_json::from_str(&current_tool_json).unwrap_or(json!({}));
                        assistant_blocks.push(ContentBlock::ToolUse {
                            id: current_tool_id.clone(),
                            name: current_tool_name.clone(),
                            input,
                            caller: None,
                        });
                        current_tool_name.clear();
                        current_tool_id.clear();
                        current_tool_json.clear();
                    } else if !current_text.is_empty() {
                        assistant_blocks.push(ContentBlock::Text {
                            text: current_text.clone(),
                            citations: vec![],
                            cache_control: None,
                        });
                        current_text.clear();
                    }
                    println!();
                }
                Ok(MessageStreamEvent::MessageStop) => {
                    println!();
                }
                Ok(_) => {}
                Err(err) => eprintln!("stream parse error: {err}"),
            }
        }

        // Add the assistant turn to the conversation.
        messages.push(MessageInput {
            role: Role::Assistant,
            content: assistant_blocks.clone(),
        });

        // Process any tool use blocks and produce tool results.
        let mut tool_results: Vec<ContentBlock> = Vec::new();

        for block in &assistant_blocks {
            if let ContentBlock::ToolUse {
                id, name, input, ..
            } = block
            {
                let result_json = match name.as_str() {
                    "get_coordinates" => {
                        json!({"lat": 37.7749, "long": -122.4194})
                    }
                    "get_temperature_unit" => {
                        json!("fahrenheit")
                    }
                    "get_weather" => {
                        json!({"unit": "fahrenheit", "temperature": 65})
                    }
                    _ => {
                        json!({"error": format!("Unknown tool: {name}")})
                    }
                };

                let result_str = serde_json::to_string(&result_json)?;
                println!("[user ({name})]: {result_str}");

                tool_results.push(ContentBlock::ToolResult {
                    tool_use_id: id.clone(),
                    content: vec![ContentBlock::Text {
                        text: result_str,
                        citations: vec![],
                        cache_control: None,
                    }],
                    is_error: None,
                    cache_control: None,
                });

                // Suppress unused-variable warning for `input`.
                let _ = input;
            }
        }

        if tool_results.is_empty() {
            break;
        }

        // Add the tool results as a user message and loop back.
        messages.push(MessageInput {
            role: Role::User,
            content: tool_results,
        });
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
