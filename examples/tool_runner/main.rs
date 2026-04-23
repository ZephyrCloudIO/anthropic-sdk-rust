use anthropic_sdk::tool_runner::{BetaToolRunnerBuilder, DynamicTool, ToolError};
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

    let sum_tool = DynamicTool::new(
        "sum",
        "Add two numbers",
        new_tool_schema(
            "Adds a and b",
            json!({
                "a": {"type": "number"},
                "b": {"type": "number"}
            }),
            &["a", "b"],
        ),
        Arc::new(|input| {
            Box::pin(async move {
                let a = input
                    .get("a")
                    .and_then(serde_json::Value::as_f64)
                    .ok_or_else(|| {
                        ToolError::InvalidInput("missing numeric field 'a'".to_string())
                    })?;
                let b = input
                    .get("b")
                    .and_then(serde_json::Value::as_f64)
                    .ok_or_else(|| {
                        ToolError::InvalidInput("missing numeric field 'b'".to_string())
                    })?;
                Ok(json!({"sum": a + b}))
            })
        }),
    );

    let client = Client::builder().build();
    let mut runner = BetaToolRunnerBuilder::new(client, "claude-sonnet-4-5", 1024)
        .tool(Box::new(sum_tool))
        .max_iterations(4)
        .messages(vec![json!({
            "role": "user",
            "content": "What is the sum of 2+3 and 10+4.5? Use the sum tool for each calculation."
        })])
        .build();

    let final_message = runner.run_to_completion().await?;
    println!(
        "Final message: {}",
        serde_json::to_string_pretty(&final_message)?
    );

    Ok(())
}
