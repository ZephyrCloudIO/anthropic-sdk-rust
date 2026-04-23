use std::collections::HashMap;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use futures::Stream;
use serde_json::Value;
use tokio::task::JoinSet;

use super::tool::BetaTool;
use crate::client::{Client, ClientError, RequestOptions};

// ---------------------------------------------------------------------------
// Errors
// ---------------------------------------------------------------------------

/// Errors produced by the tool runner.
#[non_exhaustive]
#[derive(Debug, thiserror::Error)]
pub enum RunnerError {
    #[error("API error: {0}")]
    Api(#[from] ClientError),

    #[error("Tool error: {0}")]
    Tool(String),

    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("Max iterations ({0}) reached")]
    MaxIterations(usize),
}

// ---------------------------------------------------------------------------
// Builder
// ---------------------------------------------------------------------------

/// Fluent builder for [`BetaToolRunner`].
pub struct BetaToolRunnerBuilder {
    client: Client,
    tools: Vec<Box<dyn BetaTool>>,
    model: String,
    max_tokens: u64,
    max_iterations: usize,
    messages: Vec<Value>,
    system: Option<Value>,
    extra_params: serde_json::Map<String, Value>,
    betas: Vec<String>,
}

impl BetaToolRunnerBuilder {
    /// Create a new builder.  `max_tokens` is required by the API.
    pub fn new(client: Client, model: impl Into<String>, max_tokens: u64) -> Self {
        Self {
            client,
            tools: Vec::new(),
            model: model.into(),
            max_tokens,
            max_iterations: 0, // 0 = unlimited, matching Go default
            messages: Vec::new(),
            system: None,
            extra_params: serde_json::Map::new(),
            betas: Vec::new(),
        }
    }

    /// Register a single tool.
    pub fn tool(mut self, tool: Box<dyn BetaTool>) -> Self {
        self.tools.push(tool);
        self
    }

    /// Register multiple tools at once.
    pub fn tools(mut self, tools: Vec<Box<dyn BetaTool>>) -> Self {
        self.tools.extend(tools);
        self
    }

    /// Maximum number of API round-trips. 0 means unlimited (the default).
    pub fn max_iterations(mut self, n: usize) -> Self {
        self.max_iterations = n;
        self
    }

    /// Set the initial conversation messages.
    pub fn messages(mut self, msgs: Vec<Value>) -> Self {
        self.messages = msgs;
        self
    }

    /// Set the system prompt.
    pub fn system(mut self, sys: Value) -> Self {
        self.system = Some(sys);
        self
    }

    /// Set additional top-level parameters that will be merged into every
    /// API request body (e.g. `temperature`, `top_p`, metadata, etc.).
    pub fn extra_param(mut self, key: impl Into<String>, value: Value) -> Self {
        self.extra_params.insert(key.into(), value);
        self
    }

    /// Set the beta headers to include with each API request.
    ///
    /// Each entry is sent as a separate `anthropic-beta` header value.
    /// Matching Go behaviour, no betas are included by default — the caller
    /// must specify them explicitly.
    pub fn betas(mut self, betas: Vec<String>) -> Self {
        self.betas = betas;
        self
    }

    /// Consume the builder and produce the runner.
    pub fn build(self) -> BetaToolRunner {
        let mut tool_map: HashMap<String, Arc<dyn BetaTool>> =
            HashMap::with_capacity(self.tools.len());
        for tool in self.tools {
            let arc: Arc<dyn BetaTool> = Arc::from(tool);
            tool_map.insert(arc.name().to_string(), arc);
        }

        BetaToolRunner {
            client: self.client,
            tools: tool_map,
            model: self.model,
            max_tokens: self.max_tokens,
            max_iterations: self.max_iterations,
            messages: self.messages,
            system: self.system,
            last_message: None,
            iteration_count: 0,
            completed: false,
            extra_params: self.extra_params,
            betas: self.betas,
        }
    }
}

// ---------------------------------------------------------------------------
// Runner
// ---------------------------------------------------------------------------

/// An agentic loop that calls the Anthropic beta messages API, executes
/// requested tools, and feeds results back until the model is done.
///
/// Mirrors the Go `BetaToolRunner` behaviour.
pub struct BetaToolRunner {
    client: Client,
    tools: HashMap<String, Arc<dyn BetaTool>>,
    model: String,
    max_tokens: u64,
    max_iterations: usize,
    messages: Vec<Value>,
    system: Option<Value>,
    last_message: Option<Value>,
    iteration_count: usize,
    completed: bool,
    extra_params: serde_json::Map<String, Value>,
    betas: Vec<String>,
}

impl BetaToolRunner {
    /// Convenience: start building a runner.
    pub fn builder(
        client: Client,
        model: impl Into<String>,
        max_tokens: u64,
    ) -> BetaToolRunnerBuilder {
        BetaToolRunnerBuilder::new(client, model, max_tokens)
    }

    // -- accessors ----------------------------------------------------------

    /// The most recent API response message, if any.
    pub fn last_message(&self) -> Option<&Value> {
        self.last_message.as_ref()
    }

    /// The full conversation history.
    pub fn messages(&self) -> &[Value] {
        &self.messages
    }

    /// How many API round-trips have been made so far.
    pub fn iteration_count(&self) -> usize {
        self.iteration_count
    }

    /// Whether the runner considers the conversation finished.
    pub fn is_completed(&self) -> bool {
        self.completed
    }

    /// Append additional messages (e.g. user follow-ups) to the conversation.
    pub fn append_messages(&mut self, msgs: Vec<Value>) {
        self.messages.extend(msgs);
    }

    // -- core loop ----------------------------------------------------------

    /// Execute a single turn of the agentic loop:
    ///
    /// 1. Build the request body.
    /// 2. POST to the beta messages API.
    /// 3. If the response contains `tool_use` blocks, execute tools (in
    ///    parallel) and append a user message with the results.
    /// 4. If there are no `tool_use` blocks, mark the conversation as
    ///    completed.
    ///
    /// Returns the raw API response.
    pub async fn next_message(&mut self) -> Result<Value, RunnerError> {
        if self.completed {
            if let Some(ref msg) = self.last_message {
                return Ok(msg.clone());
            }
            return Err(RunnerError::Tool(
                "Runner already completed with no message".into(),
            ));
        }

        // 1. Build the request body ----------------------------------------
        let body = self.build_request_body(false);

        // 2. Call the API ---------------------------------------------------
        let options = self.build_request_options()?;

        let response: Value = self
            .client
            .post_json_with_options("v1/messages", &body, options)
            .await
            .map_err(RunnerError::Api)?;

        // 3. Append the assistant message to conversation -------------------
        self.iteration_count += 1;
        self.last_message = Some(response.clone());
        self.messages
            .push(assistant_message_from_response(&response));

        // 4. Check for tool_use blocks --------------------------------------
        let tool_use_blocks = extract_tool_use_blocks(&response);

        if tool_use_blocks.is_empty() {
            self.completed = true;
        } else {
            // If we've hit the iteration cap, stop before executing tools
            // (matches Go: NextMessage returns before executing pending tools at limit)
            if self.max_iterations > 0 && self.iteration_count >= self.max_iterations {
                self.completed = true;
                return Ok(response);
            }

            // Execute tools in parallel
            let results = execute_tools(&self.tools, tool_use_blocks).await;

            // Append user message with tool results
            let user_msg = serde_json::json!({
                "role": "user",
                "content": results,
            });
            self.messages.push(user_msg);
        }

        Ok(response)
    }

    /// Run the full agentic loop until the model stops using tools or the
    /// iteration cap is reached.
    pub async fn run_to_completion(&mut self) -> Result<Value, RunnerError> {
        loop {
            let msg = self.next_message().await?;

            if self.completed {
                return Ok(msg);
            }
        }
    }

    /// One streaming turn: call the API with `stream: true`, yield SSE events
    /// as `serde_json::Value`s via the returned stream, then execute any
    /// `tool_use` blocks found in the accumulated message.
    ///
    /// After the stream is fully consumed, call [`is_completed()`] to check
    /// whether the agentic loop should continue. If tool calls were present
    /// and executed, you can call `next_message()` or
    /// `next_message_streaming()` again for the next turn.
    pub async fn next_message_streaming(&mut self) -> Result<ToolRunnerStream, RunnerError> {
        if self.completed {
            if let Some(ref msg) = self.last_message {
                return Ok(ToolRunnerStream::completed(msg.clone()));
            }
            return Err(RunnerError::Tool(
                "Runner already completed with no message".into(),
            ));
        }

        // 1. Build the request body (same as next_message) with "stream": true
        let body = self.build_request_body(true);

        // 2. Call the API with SSE accept header
        let options = self.build_request_options()?;

        let response = self
            .client
            .post_sse_with_options("v1/messages", &body, options)
            .await
            .map_err(RunnerError::Api)?;

        // 3. Wrap the response bytes stream into an SSE line-based stream.
        //    We use the same pattern as the SDK's streaming infrastructure:
        //    split into lines, then feed through the SSE adapter.
        let byte_stream = response.bytes_stream();
        let line_stream = BytesToLines::new(byte_stream);
        let sse_adapter = crate::streaming::SseAdapter::new(line_stream).into_json::<Value>();

        // We need to accumulate the full message *and* yield events.
        // Strategy: return a stream wrapper that accumulates internally, then
        // the caller calls `finish_streaming()` to execute tools.
        Ok(ToolRunnerStream {
            inner: ToolRunnerStreamInner::Active {
                sse: Box::pin(sse_adapter),
                accumulated_content: Vec::new(),
            },
        })
    }

    /// Run the full agentic loop with streaming. Each turn uses SSE streaming
    /// for the API call. Returns the final message when the model stops using
    /// tools or max iterations is reached.
    ///
    /// This is the streaming equivalent of [`run_to_completion()`].
    pub async fn run_to_completion_streaming(&mut self) -> Result<Value, RunnerError> {
        loop {
            // 1. Get the stream
            let stream = self.next_message_streaming().await?;

            // 2. Collect all events
            use futures::StreamExt;
            let events: Vec<Value> = stream
                .collect::<Vec<Result<Value, RunnerError>>>()
                .await
                .into_iter()
                .collect::<Result<Vec<_>, _>>()?;

            // 3. Finish streaming (processes tools, updates state)
            let msg = self.finish_streaming(events).await?;

            // 4. Check completion
            if self.completed {
                return Ok(msg);
            }
        }
    }

    /// Must be called after `next_message_streaming()` has been fully consumed
    /// (i.e. the stream returned `None`). This processes the accumulated
    /// message: appends it to conversation history, executes tool calls, and
    /// updates the runner state.
    ///
    /// Returns the accumulated assistant message (as a `Value`).
    ///
    /// If `accumulated_events` is empty and there is a previous `last_message`,
    /// the previous message is returned. If there is no prior message either,
    /// an error is returned.
    pub async fn finish_streaming(
        &mut self,
        accumulated_events: Vec<Value>,
    ) -> Result<Value, RunnerError> {
        // Handle the empty-events edge case gracefully.
        if accumulated_events.is_empty() {
            if let Some(ref msg) = self.last_message {
                return Ok(msg.clone());
            }
            return Err(RunnerError::Tool(
                "finish_streaming called with no events and no prior message".into(),
            ));
        }

        // Reconstruct the final message from accumulated SSE events.
        // The last `message_stop` event's accumulated state typically contains
        // the complete message. We look for a `message_delta` with
        // `stop_reason`, or build from content_block events.
        let response = reconstruct_message_from_events(&accumulated_events);

        self.iteration_count += 1;
        self.last_message = Some(response.clone());
        self.messages
            .push(assistant_message_from_response(&response));

        let tool_use_blocks = extract_tool_use_blocks(&response);

        if tool_use_blocks.is_empty() {
            self.completed = true;
        } else {
            if self.max_iterations > 0 && self.iteration_count >= self.max_iterations {
                self.completed = true;
                return Ok(response);
            }

            let results = execute_tools(&self.tools, tool_use_blocks).await;
            let user_msg = serde_json::json!({
                "role": "user",
                "content": results,
            });
            self.messages.push(user_msg);
        }

        Ok(response)
    }

    // -- private helpers ---------------------------------------------------

    /// Build the JSON request body for the messages API.
    fn build_request_body(&self, stream: bool) -> Value {
        let tools_param: Vec<Value> = self
            .tools
            .values()
            .map(|t| {
                serde_json::json!({
                    "name": t.name(),
                    "description": t.description(),
                    "input_schema": t.input_schema(),
                })
            })
            .collect();

        let mut body = serde_json::json!({
            "model": self.model,
            "max_tokens": self.max_tokens,
            "tools": tools_param,
            "messages": self.messages,
        });

        if stream {
            if let Some(obj) = body.as_object_mut() {
                obj.insert("stream".to_string(), Value::Bool(true));
            }
        }

        if let Some(ref sys) = self.system {
            if let Some(obj) = body.as_object_mut() {
                obj.insert("system".to_string(), sys.clone());
            }
        }

        // Merge extra params
        if let Some(obj) = body.as_object_mut() {
            for (k, v) in &self.extra_params {
                obj.entry(k.clone()).or_insert_with(|| v.clone());
            }
        }

        body
    }

    /// Build [`RequestOptions`] with the beta flag and all configured beta
    /// headers.
    fn build_request_options(&self) -> Result<RequestOptions, RunnerError> {
        let mut options = RequestOptions::new().with_beta_flag();
        for beta in &self.betas {
            options = options.with_beta_header(beta).map_err(RunnerError::Api)?;
        }
        Ok(options)
    }
}

// ---------------------------------------------------------------------------
// Streaming types
// ---------------------------------------------------------------------------

/// A stream of SSE events produced by [`BetaToolRunner::next_message_streaming`].
///
/// Yields `serde_json::Value` items for each SSE event from the API.
/// After fully consuming the stream, pass the accumulated events to
/// [`BetaToolRunner::finish_streaming`] to execute tools and advance the
/// conversation.
pub struct ToolRunnerStream {
    inner: ToolRunnerStreamInner,
}

enum ToolRunnerStreamInner {
    Active {
        sse: Pin<Box<dyn Stream<Item = Result<Value, crate::streaming::SseError>> + Send + Unpin>>,
        accumulated_content: Vec<Value>,
    },
    /// Returned when the runner was already completed.
    Completed(Option<Value>),
}

impl ToolRunnerStream {
    fn completed(msg: Value) -> Self {
        Self {
            inner: ToolRunnerStreamInner::Completed(Some(msg)),
        }
    }
}

impl Stream for ToolRunnerStream {
    type Item = Result<Value, RunnerError>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        match &mut this.inner {
            ToolRunnerStreamInner::Active {
                sse,
                accumulated_content,
            } => match sse.as_mut().poll_next(cx) {
                Poll::Ready(Some(Ok(value))) => {
                    accumulated_content.push(value.clone());
                    Poll::Ready(Some(Ok(value)))
                }
                Poll::Ready(Some(Err(e))) => {
                    Poll::Ready(Some(Err(RunnerError::Tool(e.to_string()))))
                }
                Poll::Ready(None) => Poll::Ready(None),
                Poll::Pending => Poll::Pending,
            },
            ToolRunnerStreamInner::Completed(msg) => {
                if let Some(m) = msg.take() {
                    Poll::Ready(Some(Ok(m)))
                } else {
                    Poll::Ready(None)
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// BytesToLines adapter: splits a bytes stream into lines for the SSE adapter
// ---------------------------------------------------------------------------

/// Converts a stream of `bytes::Bytes` chunks into a stream of lines (`String`).
///
/// This handles the case where a chunk boundary falls in the middle of a line.
struct BytesToLines<S> {
    source: S,
    buffer: String,
    done: bool,
}

impl<S> BytesToLines<S> {
    fn new(source: S) -> Self {
        Self {
            source,
            buffer: String::new(),
            done: false,
        }
    }
}

impl<S> Unpin for BytesToLines<S> where S: Unpin {}

impl<S, E> Stream for BytesToLines<S>
where
    S: Stream<Item = Result<bytes::Bytes, E>> + Unpin,
    E: std::fmt::Display,
{
    type Item = Result<String, String>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();

        loop {
            // If we have a complete line in the buffer, yield it.
            if let Some(pos) = this.buffer.find('\n') {
                let line = this.buffer[..pos].to_string();
                this.buffer.drain(..=pos);
                return Poll::Ready(Some(Ok(line)));
            }

            if this.done {
                // Yield any remaining data as a final line.
                if !this.buffer.is_empty() {
                    let line = std::mem::take(&mut this.buffer);
                    return Poll::Ready(Some(Ok(line)));
                }
                return Poll::Ready(None);
            }

            match Pin::new(&mut this.source).poll_next(cx) {
                Poll::Ready(Some(Ok(bytes))) => {
                    let chunk = String::from_utf8_lossy(&bytes);
                    this.buffer.push_str(&chunk);
                }
                Poll::Ready(Some(Err(e))) => {
                    this.done = true;
                    return Poll::Ready(Some(Err(e.to_string())));
                }
                Poll::Ready(None) => {
                    this.done = true;
                    // Loop back to flush remaining buffer.
                }
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Build a minimal assistant message value from the API response so it can be
/// appended to the conversation history.
fn assistant_message_from_response(response: &Value) -> Value {
    // The API response already contains "role" and "content"; extract them.
    let content = response
        .get("content")
        .cloned()
        .unwrap_or(Value::Array(vec![]));

    serde_json::json!({
        "role": "assistant",
        "content": content,
    })
}

/// Extract `(id, name, input)` tuples from `tool_use` content blocks.
fn extract_tool_use_blocks(response: &Value) -> Vec<(String, String, Value)> {
    let mut out = Vec::new();
    if let Some(blocks) = response.get("content").and_then(|c| c.as_array()) {
        for block in blocks {
            if block.get("type").and_then(|t| t.as_str()) == Some("tool_use") {
                let id = block
                    .get("id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let name = block
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let input = block
                    .get("input")
                    .cloned()
                    .unwrap_or(Value::Object(Default::default()));
                out.push((id, name, input));
            }
        }
    }
    out
}

/// Reconstruct a complete API-style message from accumulated SSE events.
///
/// The Anthropic streaming protocol emits events like:
/// - `message_start` (contains the initial `message` skeleton)
/// - `content_block_start` / `content_block_delta` / `content_block_stop`
/// - `message_delta` (contains `stop_reason`, usage updates)
/// - `message_stop`
///
/// We merge them into a single `Value` that matches the shape of a
/// non-streaming response so the rest of the runner logic works unchanged.
fn reconstruct_message_from_events(events: &[Value]) -> Value {
    let mut message = serde_json::json!({
        "role": "assistant",
        "content": [],
    });

    // Running state for content blocks being built.
    let mut content_blocks: Vec<Value> = Vec::new();
    let mut current_block: Option<Value> = None;

    for event in events {
        let event_type = event.get("type").and_then(|t| t.as_str()).unwrap_or("");

        match event_type {
            "message_start" => {
                if let Some(msg) = event.get("message") {
                    message = msg.clone();
                    // Reset content — we'll rebuild from block events.
                    if let Some(obj) = message.as_object_mut() {
                        obj.insert("content".to_string(), Value::Array(Vec::new()));
                    }
                }
            }
            "content_block_start" => {
                current_block = event.get("content_block").cloned();
            }
            "content_block_delta" => {
                if let (Some(block), Some(delta)) = (&mut current_block, event.get("delta")) {
                    let delta_type = delta.get("type").and_then(|t| t.as_str()).unwrap_or("");
                    match delta_type {
                        "text_delta" => {
                            if let Some(new_text) = delta.get("text").and_then(|t| t.as_str()) {
                                let existing =
                                    block.get("text").and_then(|t| t.as_str()).unwrap_or("");
                                let combined = format!("{existing}{new_text}");
                                if let Some(obj) = block.as_object_mut() {
                                    obj.insert("text".to_string(), Value::String(combined));
                                }
                            }
                        }
                        "input_json_delta" => {
                            if let Some(partial) =
                                delta.get("partial_json").and_then(|t| t.as_str())
                            {
                                let existing = block
                                    .get("_partial_json")
                                    .and_then(|t| t.as_str())
                                    .unwrap_or("");
                                let combined = format!("{existing}{partial}");
                                if let Some(obj) = block.as_object_mut() {
                                    obj.insert(
                                        "_partial_json".to_string(),
                                        Value::String(combined),
                                    );
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            "content_block_stop" => {
                if let Some(mut block) = current_block.take() {
                    // If we accumulated partial JSON for a tool_use block,
                    // parse it into the `input` field.
                    if let Some(partial) = block
                        .as_object_mut()
                        .and_then(|obj| obj.remove("_partial_json"))
                    {
                        if let Some(json_str) = partial.as_str() {
                            let parsed = serde_json::from_str::<Value>(json_str)
                                .unwrap_or(Value::Object(Default::default()));
                            if let Some(obj) = block.as_object_mut() {
                                obj.insert("input".to_string(), parsed);
                            }
                        }
                    }
                    content_blocks.push(block);
                }
            }
            "message_delta" => {
                // Merge top-level fields like stop_reason and usage.
                if let Some(delta) = event.get("delta") {
                    if let (Some(msg_obj), Some(delta_obj)) =
                        (message.as_object_mut(), delta.as_object())
                    {
                        for (k, v) in delta_obj {
                            msg_obj.insert(k.clone(), v.clone());
                        }
                    }
                }
                if let Some(usage) = event.get("usage") {
                    if let Some(obj) = message.as_object_mut() {
                        obj.insert("usage".to_string(), usage.clone());
                    }
                }
            }
            _ => {}
        }
    }

    // Install the accumulated content blocks into the message.
    if let Some(obj) = message.as_object_mut() {
        obj.insert("content".to_string(), Value::Array(content_blocks));
    }

    message
}

/// Execute a batch of tool calls in parallel via [`JoinSet`].
///
/// **Tool errors are RECOVERABLE**: failures are encoded as `tool_result`
/// blocks with `is_error: true` so the model can self-correct.
///
/// Results are returned in the same order as the input `tool_use_blocks`,
/// regardless of which tool finishes first. This matches the Go SDK behaviour
/// where results are stored by index.
async fn execute_tools(
    tools: &HashMap<String, Arc<dyn BetaTool>>,
    tool_use_blocks: Vec<(String, String, Value)>,
) -> Vec<Value> {
    let count = tool_use_blocks.len();
    let mut set = JoinSet::new();

    for (index, (id, name, input)) in tool_use_blocks.into_iter().enumerate() {
        let tool = tools.get(&name).cloned();
        set.spawn(async move {
            let result = if let Some(tool) = tool {
                match tool.execute(input).await {
                    Ok(output) => serde_json::json!({
                        "type": "tool_result",
                        "tool_use_id": id,
                        "content": output.to_string(),
                    }),
                    Err(e) => serde_json::json!({
                        "type": "tool_result",
                        "tool_use_id": id,
                        "content": e.to_string(),
                        "is_error": true,
                    }),
                }
            } else {
                serde_json::json!({
                    "type": "tool_result",
                    "tool_use_id": id,
                    "content": format!("Tool '{}' not found", name),
                    "is_error": true,
                })
            };
            (index, result)
        });
    }

    // Collect results and sort by original index to preserve request ordering.
    let mut indexed_results: Vec<(usize, Value)> = Vec::with_capacity(count);
    while let Some(join_result) = set.join_next().await {
        match join_result {
            Ok((idx, val)) => indexed_results.push((idx, val)),
            Err(e) => indexed_results.push((
                usize::MAX,
                serde_json::json!({
                    "type": "tool_result",
                    "tool_use_id": "unknown",
                    "content": format!("Task panicked: {}", e),
                    "is_error": true,
                }),
            )),
        }
    }
    indexed_results.sort_by_key(|(idx, _)| *idx);
    indexed_results.into_iter().map(|(_, val)| val).collect()
}
