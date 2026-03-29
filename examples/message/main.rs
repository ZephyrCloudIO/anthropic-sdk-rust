use anthropic_sdk::streaming::JsonlAdapter;
use anthropic_sdk::types::batch::MessageBatchResultItem;
use anthropic_sdk::types::completion::{Completion, CompletionRequest};
use anthropic_sdk::types::message::{ContentBlock, Message, MessageInput, MessageRequest, Role};
use anthropic_sdk::types::model::Model;
use anthropic_sdk::Client;
use futures::{stream, StreamExt};
use serde_json::Value;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    if !has_api_key() {
        print_api_key_guidance();
        return Ok(());
    }

    let client = Client::builder().build();
    let model = selected_model();

    let request = MessageRequest {
        model: model.clone(),
        max_tokens: 256,
        messages: vec![MessageInput {
            role: Role::User,
            content: vec![ContentBlock::Text {
                text: "Give me a one-line Rust tip for writing reliable async code.".to_string(),
                citations: vec![],
                cache_control: None,
            }],
        }],
        ..Default::default()
    };

    let message: Message = client.messages.create(&request).await?;
    if let Some(text) = first_text(&message.content) {
        println!("message: {text}");
    }

    let completion_request = CompletionRequest {
        model: Model::Other("claude-2.1".to_string()),
        prompt: "\n\nHuman: Give me a short coding proverb.\n\nAssistant:".to_string(),
        max_tokens_to_sample: 64,
        ..Default::default()
    };
    let completion: Completion = client.completions.create(&completion_request).await?;
    println!("completion: {}", completion.completion.trim());

    let models: Value = client.models.list().await?;
    let model_count = models
        .get("data")
        .and_then(Value::as_array)
        .map_or(0, std::vec::Vec::len);
    println!("models.list returned {model_count} models");

    if let Ok(batch_id) = std::env::var("ANTHROPIC_BATCH_ID") {
        let response = client.batches.results_streaming(batch_id).await?;
        let body = response.text().await?;
        let lines = body
            .lines()
            .map(|line| Ok::<String, String>(line.to_string()))
            .collect::<Vec<_>>();

        let mut stream =
            JsonlAdapter::<_, String, MessageBatchResultItem>::new(stream::iter(lines));
        while let Some(item) = stream.next().await {
            match item {
                Ok(result) => println!("batch result item: {}", result.custom_id),
                Err(err) => eprintln!("batch result decode error: {err}"),
            }
        }
    } else {
        let batches: Value = client.batches.list().await?;
        let batch_count = batches
            .get("data")
            .and_then(Value::as_array)
            .map_or(0, std::vec::Vec::len);
        println!("batches.list returned {batch_count} batches");
        println!("set ANTHROPIC_BATCH_ID to parse batch JSONL results in this example");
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

fn first_text(blocks: &[ContentBlock]) -> Option<&str> {
    blocks.iter().find_map(|block| match block {
        ContentBlock::Text { text, .. } => Some(text.as_str()),
        _ => None,
    })
}
