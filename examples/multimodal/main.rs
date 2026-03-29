use anthropic_sdk::types::message::{
    ContentBlock, ImageSource, Message, MessageInput, MessageRequest, Role,
};
use anthropic_sdk::types::model::Model;
use anthropic_sdk::Client;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    if !has_api_key() {
        print_api_key_guidance();
        return Ok(());
    }

    let image_url = std::env::var("ANTHROPIC_IMAGE_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| {
            "https://upload.wikimedia.org/wikipedia/commons/7/7d/Dog_face.png".to_string()
        });

    let client = Client::builder().build();
    let request = MessageRequest {
        model: selected_model(),
        max_tokens: 256,
        messages: vec![MessageInput {
            role: Role::User,
            content: vec![
                ContentBlock::Text {
                    text: "Describe this image in one sentence.".to_string(),
                    citations: vec![],
                    cache_control: None,
                },
                ContentBlock::Image {
                    source: ImageSource::Url { url: image_url },
                },
            ],
        }],
        ..Default::default()
    };

    let message: Message = client.messages.create(&request).await?;
    for block in message.content {
        if let ContentBlock::Text { text, .. } = block {
            println!("{text}");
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
