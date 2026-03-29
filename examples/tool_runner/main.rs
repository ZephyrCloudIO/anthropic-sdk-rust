use anthropic_sdk::tool_runner::{new_tool, BetaToolRunner, ToolCall, ToolError};
use anthropic_sdk::util::new_tool_schema;
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sum_tool = new_tool(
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
        |input| async move {
            let a = input
                .get("a")
                .and_then(serde_json::Value::as_f64)
                .ok_or_else(|| ToolError::InvalidInput("missing numeric field 'a'".to_string()))?;
            let b = input
                .get("b")
                .and_then(serde_json::Value::as_f64)
                .ok_or_else(|| ToolError::InvalidInput("missing numeric field 'b'".to_string()))?;
            Ok(json!({"sum": a + b}))
        },
    );

    let runner = BetaToolRunner::new(vec![sum_tool]).with_max_iterations(4);
    let planned_calls = vec![vec![
        ToolCall {
            id: "call-1".to_string(),
            name: "sum".to_string(),
            input: json!({"a": 2, "b": 3}),
        },
        ToolCall {
            id: "call-2".to_string(),
            name: "sum".to_string(),
            input: json!({"a": 10, "b": 4.5}),
        },
    ]];

    let outputs = runner.run_to_completion(planned_calls).await?;
    for output in outputs {
        println!(
            "iteration={} call={} tool={} result={}",
            output.iteration, output.call_id, output.tool_name, output.result
        );
    }

    Ok(())
}
