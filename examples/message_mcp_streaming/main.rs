use anthropic_sdk::streaming::SseAdapter;
use anthropic_sdk::types::message::{
    ContentBlock, ContentBlockDelta, MessageInput, MessageRequest, MessageStreamEvent, Role,
};
use anthropic_sdk::types::model::Model;
use anthropic_sdk::Client;
use futures::{stream, StreamExt};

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
                text: "Use tools if needed and narrate your reasoning in one sentence.".to_string(),
                citations: vec![],
                cache_control: None,
            }],
        }],
        ..Default::default()
    };

    let betas = ["computer-use-2025-01-24"];
    let response = client
        .beta
        .messages
        .create_streaming(&request, &betas)
        .await?;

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
            Ok(MessageStreamEvent::MessageStop) => println!("\nstream complete"),
            Ok(MessageStreamEvent::Ping) => {}
            Ok(other) => println!("event: {:?}", other),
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
