use anthropic_sdk::tool_runner::{new_tool, BetaToolRunner, ToolCall, ToolRunnerEvent};
use anthropic_sdk::util::new_tool_schema;
use futures::StreamExt;
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let echo_tool = new_tool(
        "echo",
        "Echo input back",
        new_tool_schema(
            "Echo payload",
            json!({
                "message": {"type": "string"}
            }),
            &["message"],
        ),
        |input| async move { Ok(json!({"echo": input})) },
    );

    let runner = BetaToolRunner::new(vec![echo_tool]).with_max_iterations(2);
    let planned_calls = vec![
        vec![ToolCall {
            id: "c1".to_string(),
            name: "echo".to_string(),
            input: json!({"message": "hello"}),
        }],
        vec![ToolCall {
            id: "c2".to_string(),
            name: "echo".to_string(),
            input: json!({"message": "world"}),
        }],
    ];

    let mut events = runner.run_streaming(planned_calls);
    while let Some(event) = events.next().await {
        match event {
            Ok(ToolRunnerEvent::ToolResult(output)) => {
                println!("tool result {} => {}", output.call_id, output.result);
            }
            Ok(ToolRunnerEvent::IterationComplete(iteration)) => {
                println!("iteration {iteration} complete");
            }
            Ok(ToolRunnerEvent::MaxIterationsReached) => {
                println!("max iterations reached");
            }
            Err(err) => {
                eprintln!("runner error: {err}");
                break;
            }
        }
    }

    Ok(())
}
