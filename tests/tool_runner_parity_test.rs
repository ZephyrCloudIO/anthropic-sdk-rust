#![allow(dead_code)]

use futures::StreamExt;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use tokio::sync::Barrier;
use tokio::time::{timeout, Duration};

mod common;

#[path = "../src/tool_runner/runner.rs"]
mod runner;
#[path = "../src/tool_runner/tool.rs"]
mod tool;

fn output_snapshot(outputs: &[runner::ToolRunnerOutput]) -> Vec<Value> {
    outputs
        .iter()
        .map(|output| {
            json!({
                "iteration": output.iteration,
                "call_id": output.call_id,
                "tool_name": output.tool_name,
                "result": output.result,
            })
        })
        .collect()
}

fn describe_runner_error(err: &runner::RunnerError) -> String {
    match err {
        runner::RunnerError::UnknownTool(name) => format!("unknown_tool:{name}"),
        runner::RunnerError::Join(message) => format!("join:{message}"),
        runner::RunnerError::Tool(tool::ToolError::InvalidInput(message)) => {
            format!("tool_invalid_input:{message}")
        }
        runner::RunnerError::Tool(tool::ToolError::Execution(message)) => {
            format!("tool_execution:{message}")
        }
    }
}

#[tokio::test]
async fn parity_basic_uses_cassette_and_golden_fixtures() {
    let cassette = common::load_cassette("tool_runner_basic");
    let stop_reasons = common::cassette_stop_reasons(&cassette);

    assert_eq!(cassette.version, 1);
    assert_eq!(cassette.interactions.len(), 2);
    assert_eq!(
        stop_reasons,
        vec!["tool_use".to_string(), "end_turn".to_string()]
    );
    assert_eq!(common::cassette_tool_use_count(&cassette), 1);
    assert!(!common::cassette_has_error_tool_result(&cassette));

    let weather_tool = tool::new_tool(
        "get_weather",
        "Get weather",
        json!({"type": "object"}),
        |_input| async move {
            Ok(
                json!({"assistant_text": "The current temperature in San Francisco is 68 degrees Fahrenheit."}),
            )
        },
    );

    let planned = vec![vec![runner::ToolCall {
        id: "call_1".to_string(),
        name: "get_weather".to_string(),
        input: json!({"city": "San Francisco", "units": "fahrenheit"}),
    }]];

    let run_outputs = runner::BetaToolRunner::new(vec![Arc::clone(&weather_tool)])
        .run_to_completion(planned.clone())
        .await
        .expect("basic run_to_completion should succeed");
    let stream_events = runner::BetaToolRunner::new(vec![weather_tool])
        .run_streaming(planned)
        .collect::<Vec<_>>()
        .await;

    let streamed_outputs = stream_events
        .iter()
        .filter_map(|event| match event {
            Ok(runner::ToolRunnerEvent::ToolResult(output)) => Some(output.clone()),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(streamed_outputs, run_outputs);

    let assistant_text = run_outputs[0]
        .result
        .get("assistant_text")
        .and_then(Value::as_str)
        .expect("assistant_text must be present");
    common::compare_golden("tool_runner_basic", &format!("{assistant_text}\n"));

    let summary = json!({
        "cassette": {
            "interactions": cassette.interactions.len(),
            "stop_reasons": stop_reasons,
            "tool_use_count": common::cassette_tool_use_count(&cassette),
            "has_error_tool_result": common::cassette_has_error_tool_result(&cassette),
        },
        "run_to_completion": output_snapshot(&run_outputs),
        "streaming": {
            "event_count": stream_events.len(),
            "iteration_complete": stream_events
                .iter()
                .filter_map(|event| match event {
                    Ok(runner::ToolRunnerEvent::IterationComplete(iteration)) => Some(*iteration),
                    _ => None,
                })
                .collect::<Vec<_>>(),
            "max_iterations_reached": stream_events
                .iter()
                .any(|event| matches!(event, Ok(runner::ToolRunnerEvent::MaxIterationsReached))),
        },
    });
    common::compare_golden_json("tool_runner_parity_basic", &summary);
}

#[tokio::test]
async fn parity_concurrent_is_fixture_driven_and_deterministic() {
    let cassette = common::load_cassette("tool_runner_concurrent");
    let stop_reasons = common::cassette_stop_reasons(&cassette);

    assert_eq!(cassette.version, 1);
    assert!(cassette.interactions.len() >= 3);
    assert!(stop_reasons.iter().any(|reason| reason == "tool_use"));
    assert!(stop_reasons.iter().any(|reason| reason == "end_turn"));

    let active_calls = Arc::new(AtomicUsize::new(0));
    let max_active_calls = Arc::new(AtomicUsize::new(0));
    let barrier = Arc::new(Barrier::new(3));
    let weather_tool = tool::new_tool(
        "get_weather",
        "Get weather for a city",
        json!({"type": "object"}),
        {
            let active_calls = Arc::clone(&active_calls);
            let max_active_calls = Arc::clone(&max_active_calls);
            let barrier = Arc::clone(&barrier);
            move |input| {
                let active_calls = Arc::clone(&active_calls);
                let max_active_calls = Arc::clone(&max_active_calls);
                let barrier = Arc::clone(&barrier);
                async move {
                    let current = active_calls.fetch_add(1, Ordering::SeqCst) + 1;
                    loop {
                        let previous = max_active_calls.load(Ordering::SeqCst);
                        if current <= previous {
                            break;
                        }
                        if max_active_calls
                            .compare_exchange(previous, current, Ordering::SeqCst, Ordering::SeqCst)
                            .is_ok()
                        {
                            break;
                        }
                    }
                    barrier.wait().await;
                    active_calls.fetch_sub(1, Ordering::SeqCst);
                    Ok(input)
                }
            }
        },
    );

    let planned = vec![vec![
        runner::ToolCall {
            id: "sf".to_string(),
            name: "get_weather".to_string(),
            input: json!({"city": "San Francisco"}),
        },
        runner::ToolCall {
            id: "ny".to_string(),
            name: "get_weather".to_string(),
            input: json!({"city": "New York"}),
        },
        runner::ToolCall {
            id: "ldn".to_string(),
            name: "get_weather".to_string(),
            input: json!({"city": "London"}),
        },
    ]];

    let run_outputs = timeout(
        Duration::from_secs(1),
        runner::BetaToolRunner::new(vec![weather_tool]).run_to_completion(planned),
    )
    .await
    .expect("concurrent run should not time out")
    .expect("concurrent run should succeed");

    assert_eq!(run_outputs.len(), 3);
    assert!(max_active_calls.load(Ordering::SeqCst) >= 2);

    let summary = json!({
        "cassette": {
            "interactions": cassette.interactions.len(),
            "stop_reasons": stop_reasons,
            "tool_use_count": common::cassette_tool_use_count(&cassette),
        },
        "runner": {
            "max_active_calls": max_active_calls.load(Ordering::SeqCst),
            "outputs": output_snapshot(&run_outputs),
        },
    });
    common::compare_golden_json("tool_runner_parity_concurrent", &summary);
}

#[tokio::test]
async fn parity_max_iterations_matches_cassette_contract() {
    let cassette = common::load_cassette("tool_runner_max_iterations");
    let stop_reasons = common::cassette_stop_reasons(&cassette);

    assert_eq!(cassette.version, 1);
    assert_eq!(cassette.interactions.len(), 2);
    assert_eq!(
        stop_reasons,
        vec!["tool_use".to_string(), "tool_use".to_string()]
    );
    assert_eq!(common::cassette_tool_use_count(&cassette), 2);

    let echo_tool = tool::new_tool(
        "get_weather",
        "Get weather",
        json!({"type": "object"}),
        |input| async move { Ok(input) },
    );
    let planned = vec![
        vec![runner::ToolCall {
            id: "step_1".to_string(),
            name: "get_weather".to_string(),
            input: json!({"city": "San Francisco"}),
        }],
        vec![runner::ToolCall {
            id: "step_2".to_string(),
            name: "get_weather".to_string(),
            input: json!({"city": "New York"}),
        }],
        vec![runner::ToolCall {
            id: "step_3".to_string(),
            name: "get_weather".to_string(),
            input: json!({"city": "London"}),
        }],
    ];

    let run_outputs = runner::BetaToolRunner::new(vec![Arc::clone(&echo_tool)])
        .with_max_iterations(2)
        .run_to_completion(planned.clone())
        .await
        .expect("max iteration run_to_completion should succeed");
    assert_eq!(run_outputs.len(), 2);
    assert!(run_outputs.iter().all(|output| output.iteration < 2));

    let stream_events = runner::BetaToolRunner::new(vec![echo_tool])
        .with_max_iterations(2)
        .run_streaming(planned)
        .collect::<Vec<_>>()
        .await;
    assert!(stream_events
        .iter()
        .any(|event| matches!(event, Ok(runner::ToolRunnerEvent::MaxIterationsReached))));

    let summary = json!({
        "cassette": {
            "interactions": cassette.interactions.len(),
            "stop_reasons": stop_reasons,
            "tool_use_count": common::cassette_tool_use_count(&cassette),
        },
        "run_to_completion": output_snapshot(&run_outputs),
        "streaming": {
            "iteration_complete": stream_events
                .iter()
                .filter_map(|event| match event {
                    Ok(runner::ToolRunnerEvent::IterationComplete(iteration)) => Some(*iteration),
                    _ => None,
                })
                .collect::<Vec<_>>(),
            "max_iterations_reached": stream_events
                .iter()
                .filter(|event| matches!(event, Ok(runner::ToolRunnerEvent::MaxIterationsReached)))
                .count(),
        },
    });
    common::compare_golden_json("tool_runner_parity_max_iterations", &summary);
}

#[tokio::test]
async fn parity_error_path_is_cassette_backed_and_offline() {
    let cassette = common::load_cassette("tool_runner_tool_call_error");
    let stop_reasons = common::cassette_stop_reasons(&cassette);

    assert_eq!(cassette.version, 1);
    assert_eq!(cassette.interactions.len(), 3);
    assert_eq!(
        stop_reasons,
        vec![
            "tool_use".to_string(),
            "tool_use".to_string(),
            "end_turn".to_string()
        ]
    );
    assert!(common::cassette_has_error_tool_result(&cassette));

    let failing_tool = tool::new_tool(
        "get_weather",
        "Get weather",
        json!({"type": "object"}),
        |_input| async move {
            Err(tool::ToolError::Execution(
                "Unexpected error, try again".to_string(),
            ))
        },
    );

    let planned = vec![vec![runner::ToolCall {
        id: "call_1".to_string(),
        name: "get_weather".to_string(),
        input: json!({"city": "San Francisco"}),
    }]];

    let run_error = runner::BetaToolRunner::new(vec![Arc::clone(&failing_tool)])
        .run_to_completion(planned.clone())
        .await
        .expect_err("error scenario should return runner error");
    let stream_events = runner::BetaToolRunner::new(vec![failing_tool])
        .run_streaming(planned)
        .collect::<Vec<_>>()
        .await;

    assert_eq!(
        describe_runner_error(&run_error),
        "tool_execution:Unexpected error, try again"
    );
    assert_eq!(stream_events.len(), 1);
    let stream_error = match &stream_events[0] {
        Err(err) => describe_runner_error(err),
        Ok(_) => "expected_error_event".to_string(),
    };

    let success_tool = tool::new_tool(
        "get_weather",
        "Get weather",
        json!({"type": "object"}),
        |_input| async move {
            Ok(
                json!({"assistant_text": "The current weather in San Francisco is sunny with a temperature of 68°F."}),
            )
        },
    );
    let success_outputs = runner::BetaToolRunner::new(vec![success_tool])
        .run_to_completion(vec![vec![runner::ToolCall {
            id: "call_1".to_string(),
            name: "get_weather".to_string(),
            input: json!({"city": "San Francisco"}),
        }]])
        .await
        .expect("success path should complete");
    let assistant_text = success_outputs[0]
        .result
        .get("assistant_text")
        .and_then(Value::as_str)
        .expect("assistant_text must be present");
    common::compare_golden(
        "tool_runner_tool_call_error_assistant",
        &format!("{assistant_text}\n"),
    );

    let summary = json!({
        "cassette": {
            "interactions": cassette.interactions.len(),
            "stop_reasons": stop_reasons,
            "tool_use_count": common::cassette_tool_use_count(&cassette),
            "has_error_tool_result": common::cassette_has_error_tool_result(&cassette),
        },
        "run_to_completion_error": describe_runner_error(&run_error),
        "streaming_error": stream_error,
        "success_replay": output_snapshot(&success_outputs),
    });
    common::compare_golden_json("tool_runner_parity_error_path", &summary);
}
