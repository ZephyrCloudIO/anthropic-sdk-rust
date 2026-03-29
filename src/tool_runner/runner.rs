use std::collections::HashMap;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::sync::Arc;

use futures::stream::Stream;
use futures::task::{Context, Poll};
use serde_json::Value;
use tokio::sync::mpsc;
use tokio::task::JoinSet;

use super::tool::{BetaTool, ToolError};

pub type RunnerResult<T> = Result<T, RunnerError>;

#[derive(Debug)]
pub enum RunnerError {
    UnknownTool(String),
    Join(String),
    Tool(ToolError),
}

impl Display for RunnerError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownTool(name) => write!(f, "unknown tool: {name}"),
            Self::Join(msg) => write!(f, "runner join error: {msg}"),
            Self::Tool(err) => write!(f, "runner tool error: {err}"),
        }
    }
}

impl Error for RunnerError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Tool(err) => Some(err),
            _ => None,
        }
    }
}

impl From<ToolError> for RunnerError {
    fn from(value: ToolError) -> Self {
        Self::Tool(value)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub input: Value,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ToolRunnerOutput {
    pub iteration: usize,
    pub call_id: String,
    pub tool_name: String,
    pub result: Value,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ToolRunnerEvent {
    ToolResult(ToolRunnerOutput),
    IterationComplete(usize),
    MaxIterationsReached,
}

pub struct BetaToolRunner {
    tools: HashMap<String, Arc<dyn BetaTool>>,
    max_iterations: usize,
}

impl BetaToolRunner {
    pub fn new(tools: Vec<Arc<dyn BetaTool>>) -> Self {
        let mut map = HashMap::with_capacity(tools.len());
        for tool in tools {
            map.insert(tool.name().to_string(), tool);
        }

        Self {
            tools: map,
            max_iterations: 8,
        }
    }

    pub fn with_max_iterations(mut self, max_iterations: usize) -> Self {
        self.max_iterations = max_iterations.max(1);
        self
    }

    pub async fn run_to_completion(
        &self,
        planned_calls: Vec<Vec<ToolCall>>,
    ) -> RunnerResult<Vec<ToolRunnerOutput>> {
        let mut outputs = Vec::new();

        for (iteration, calls) in planned_calls.into_iter().enumerate() {
            if iteration >= self.max_iterations {
                break;
            }

            let iteration_outputs = self.execute_iteration(iteration, calls).await?;
            outputs.extend(iteration_outputs);
        }

        Ok(outputs)
    }

    pub fn run_streaming(self, planned_calls: Vec<Vec<ToolCall>>) -> ToolRunnerEventStream {
        let (tx, rx) = mpsc::unbounded_channel();

        tokio::spawn(async move {
            for (iteration, calls) in planned_calls.into_iter().enumerate() {
                if iteration >= self.max_iterations {
                    let _ = tx.send(Ok(ToolRunnerEvent::MaxIterationsReached));
                    return;
                }

                match self.execute_iteration(iteration, calls).await {
                    Ok(iteration_outputs) => {
                        for output in iteration_outputs {
                            if tx.send(Ok(ToolRunnerEvent::ToolResult(output))).is_err() {
                                return;
                            }
                        }
                        if tx
                            .send(Ok(ToolRunnerEvent::IterationComplete(iteration)))
                            .is_err()
                        {
                            return;
                        }
                    }
                    Err(err) => {
                        let _ = tx.send(Err(err));
                        return;
                    }
                }
            }
        });

        ToolRunnerEventStream { receiver: rx }
    }

    async fn execute_iteration(
        &self,
        iteration: usize,
        calls: Vec<ToolCall>,
    ) -> RunnerResult<Vec<ToolRunnerOutput>> {
        let mut resolved_calls = Vec::with_capacity(calls.len());
        for call in calls {
            let tool = match self.tools.get(&call.name).cloned() {
                Some(tool) => tool,
                None => return Err(RunnerError::UnknownTool(call.name)),
            };
            resolved_calls.push((call, tool));
        }

        let mut set = JoinSet::new();
        let total_calls = resolved_calls.len();

        for (index, (call, tool)) in resolved_calls.into_iter().enumerate() {
            set.spawn(async move {
                let ToolCall { id, name, input } = call;
                let result = tool.execute(input).await;
                (index, id, name, result)
            });
        }

        let mut ordered_outputs: Vec<Option<ToolRunnerOutput>> =
            (0..total_calls).map(|_| None).collect();
        while let Some(join_result) = set.join_next().await {
            let (index, call_id, tool_name, tool_result) = match join_result {
                Ok(joined) => joined,
                Err(err) => {
                    set.abort_all();
                    return Err(RunnerError::Join(err.to_string()));
                }
            };
            let result = match tool_result {
                Ok(result) => result,
                Err(err) => {
                    set.abort_all();
                    return Err(RunnerError::Tool(err));
                }
            };
            ordered_outputs[index] = Some(ToolRunnerOutput {
                iteration,
                call_id,
                tool_name,
                result,
            });
        }

        let mut outputs = Vec::with_capacity(total_calls);
        for output in ordered_outputs.into_iter().flatten() {
            outputs.push(output);
        }

        Ok(outputs)
    }
}

pub struct ToolRunnerEventStream {
    receiver: mpsc::UnboundedReceiver<RunnerResult<ToolRunnerEvent>>,
}

impl Stream for ToolRunnerEventStream {
    type Item = RunnerResult<ToolRunnerEvent>;

    fn poll_next(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Self::Item>> {
        self.receiver.poll_recv(cx)
    }
}
