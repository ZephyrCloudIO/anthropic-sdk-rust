#![allow(dead_code)]

use futures::StreamExt;
use serde_json::json;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use tokio::sync::Barrier;
use tokio::time::{sleep, Duration};

#[path = "../src/tool_runner/runner.rs"]
mod runner;
#[path = "../src/tool_runner/tool.rs"]
mod tool;

#[tokio::test]
async fn runner_executes_calls_in_parallel_batches() {
    let echo_tool = tool::new_tool(
        "echo",
        "Echo tool",
        json!({"type": "object"}),
        |input| async move { Ok(input) },
    );

    let runner = runner::BetaToolRunner::new(vec![echo_tool]).with_max_iterations(4);
    let planned = vec![vec![
        runner::ToolCall {
            id: "1".to_string(),
            name: "echo".to_string(),
            input: json!({"n": 1}),
        },
        runner::ToolCall {
            id: "2".to_string(),
            name: "echo".to_string(),
            input: json!({"n": 2}),
        },
    ]];

    let outputs = runner
        .run_to_completion(planned)
        .await
        .expect("runner should complete");
    assert_eq!(outputs.len(), 2);
}

#[tokio::test]
async fn streaming_emits_iteration_events() {
    let echo_tool = tool::new_tool(
        "echo",
        "Echo tool",
        json!({"type": "object"}),
        |input| async move { Ok(input) },
    );

    let runner = runner::BetaToolRunner::new(vec![echo_tool]);
    let planned = vec![vec![runner::ToolCall {
        id: "1".to_string(),
        name: "echo".to_string(),
        input: json!({"n": 1}),
    }]];

    let events = runner.run_streaming(planned).collect::<Vec<_>>().await;

    assert!(events
        .iter()
        .any(|evt| { matches!(evt, Ok(runner::ToolRunnerEvent::IterationComplete(0))) }));
}

#[tokio::test]
async fn runner_respects_max_iterations_in_run_to_completion() {
    let call_count = Arc::new(AtomicUsize::new(0));
    let call_count_for_tool = Arc::clone(&call_count);
    let counted_echo = tool::new_tool(
        "echo",
        "Echo tool",
        json!({"type": "object"}),
        move |input| {
            let call_count = Arc::clone(&call_count_for_tool);
            async move {
                call_count.fetch_add(1, Ordering::SeqCst);
                Ok(input)
            }
        },
    );

    let runner = runner::BetaToolRunner::new(vec![counted_echo]).with_max_iterations(1);
    let planned = vec![
        vec![runner::ToolCall {
            id: "1".to_string(),
            name: "echo".to_string(),
            input: json!({"n": 1}),
        }],
        vec![runner::ToolCall {
            id: "2".to_string(),
            name: "echo".to_string(),
            input: json!({"n": 2}),
        }],
    ];

    let outputs = runner
        .run_to_completion(planned)
        .await
        .expect("runner should stop cleanly at max iterations");

    assert_eq!(outputs.len(), 1);
    assert_eq!(call_count.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn runner_returns_unknown_tool_without_executing_known_calls() {
    let call_count = Arc::new(AtomicUsize::new(0));
    let call_count_for_tool = Arc::clone(&call_count);
    let echo_tool = tool::new_tool(
        "echo",
        "Echo tool",
        json!({"type": "object"}),
        move |input| {
            let call_count = Arc::clone(&call_count_for_tool);
            async move {
                call_count.fetch_add(1, Ordering::SeqCst);
                Ok(input)
            }
        },
    );

    let runner = runner::BetaToolRunner::new(vec![echo_tool]);
    let planned = vec![vec![
        runner::ToolCall {
            id: "1".to_string(),
            name: "echo".to_string(),
            input: json!({"n": 1}),
        },
        runner::ToolCall {
            id: "2".to_string(),
            name: "missing".to_string(),
            input: json!({"n": 2}),
        },
    ]];

    let result = runner.run_to_completion(planned).await;
    sleep(Duration::from_millis(20)).await;

    assert!(matches!(result, Err(runner::RunnerError::UnknownTool(name)) if name == "missing"));
    assert_eq!(call_count.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn runner_executes_tools_concurrently() {
    let active_calls = Arc::new(AtomicUsize::new(0));
    let max_active_calls = Arc::new(AtomicUsize::new(0));
    let start_barrier = Arc::new(Barrier::new(2));

    let tool_impl = tool::new_tool("echo", "Echo tool", json!({"type": "object"}), {
        let active_calls = Arc::clone(&active_calls);
        let max_active_calls = Arc::clone(&max_active_calls);
        let start_barrier = Arc::clone(&start_barrier);
        move |input| {
            let active_calls = Arc::clone(&active_calls);
            let max_active_calls = Arc::clone(&max_active_calls);
            let start_barrier = Arc::clone(&start_barrier);
            async move {
                let current = active_calls.fetch_add(1, Ordering::SeqCst) + 1;
                loop {
                    let previous_max = max_active_calls.load(Ordering::SeqCst);
                    if current <= previous_max {
                        break;
                    }
                    if max_active_calls
                        .compare_exchange(previous_max, current, Ordering::SeqCst, Ordering::SeqCst)
                        .is_ok()
                    {
                        break;
                    }
                }

                start_barrier.wait().await;
                sleep(Duration::from_millis(10)).await;
                active_calls.fetch_sub(1, Ordering::SeqCst);
                Ok(input)
            }
        }
    });

    let runner = runner::BetaToolRunner::new(vec![tool_impl]);
    let planned = vec![vec![
        runner::ToolCall {
            id: "1".to_string(),
            name: "echo".to_string(),
            input: json!({"n": 1}),
        },
        runner::ToolCall {
            id: "2".to_string(),
            name: "echo".to_string(),
            input: json!({"n": 2}),
        },
    ]];

    let outputs = runner
        .run_to_completion(planned)
        .await
        .expect("parallel batch should complete");

    assert_eq!(outputs.len(), 2);
    assert!(max_active_calls.load(Ordering::SeqCst) >= 2);
}

#[tokio::test]
async fn runner_propagates_tool_errors() {
    let failing_tool = tool::new_tool(
        "explode",
        "Failing tool",
        json!({"type": "object"}),
        |_input| async move { Err(tool::ToolError::Execution("boom".to_string())) },
    );

    let runner = runner::BetaToolRunner::new(vec![failing_tool]);
    let planned = vec![vec![runner::ToolCall {
        id: "1".to_string(),
        name: "explode".to_string(),
        input: json!({}),
    }]];

    let result = runner.run_to_completion(planned).await;

    assert!(matches!(
        result,
        Err(runner::RunnerError::Tool(tool::ToolError::Execution(message))) if message == "boom"
    ));
}
