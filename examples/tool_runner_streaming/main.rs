use anthropic_sdk::tool_runner::{BetaToolRunnerBuilder, DynamicTool};
use anthropic_sdk::util::new_tool_schema;
use anthropic_sdk::Client;
use serde_json::json;
use std::sync::Arc;

fn has_api_key() -> bool {
    std::env::var("ANTHROPIC_API_KEY")
        .ok()
        .map(|v| !v.trim().is_empty())
        .unwrap_or(false)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    if !has_api_key() {
        println!("Set ANTHROPIC_API_KEY to run this example.");
        println!("Example: export ANTHROPIC_API_KEY=your-key");
        return Ok(());
    }

    let echo_tool = DynamicTool::new(
        "echo",
        "Echo input back",
        new_tool_schema(
            "Echo payload",
            json!({
                "message": {"type": "string"}
            }),
            &["message"],
        ),
        Arc::new(|input| Box::pin(async move { Ok(json!({"echo": input})) })),
    );

    let client = Client::builder().build();
    let mut runner = BetaToolRunnerBuilder::new(client, "claude-sonnet-4-5", 1024)
        .tool(Box::new(echo_tool))
        .max_iterations(2)
        .messages(vec![json!({
            "role": "user",
            "content": "Echo the message 'hello' using the echo tool."
        })])
        .build();

    let final_message = runner.run_to_completion().await?;
    println!(
        "Final message: {}",
        serde_json::to_string_pretty(&final_message)?
    );

    Ok(())
}
