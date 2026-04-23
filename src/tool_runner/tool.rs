use std::error::Error;
use std::fmt::{Display, Formatter};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde_json::Value;

pub type ToolFuture = Pin<Box<dyn Future<Output = ToolResult<Value>> + Send>>;
pub type ToolResult<T> = Result<T, ToolError>;

#[derive(Debug)]
#[non_exhaustive]
pub enum ToolError {
    InvalidInput(String),
    Execution(String),
    SchemaError(String),
}

impl Display for ToolError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidInput(msg) => write!(f, "invalid tool input: {msg}"),
            Self::Execution(msg) => write!(f, "tool execution failed: {msg}"),
            Self::SchemaError(msg) => write!(f, "schema error: {msg}"),
        }
    }
}

impl Error for ToolError {}

pub trait BetaTool: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn input_schema(&self) -> Value;
    fn execute(&self, input: Value) -> ToolFuture;
}

pub type ToolHandler = Arc<dyn Fn(Value) -> ToolFuture + Send + Sync>;

#[derive(Clone)]
pub struct DynamicTool {
    name: String,
    description: String,
    input_schema: Value,
    handler: ToolHandler,
}

impl DynamicTool {
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        input_schema: Value,
        handler: ToolHandler,
    ) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            input_schema,
            handler,
        }
    }
}

impl BetaTool for DynamicTool {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        &self.description
    }

    fn input_schema(&self) -> Value {
        self.input_schema.clone()
    }

    fn execute(&self, input: Value) -> ToolFuture {
        (self.handler)(input)
    }
}

pub fn new_tool<F, Fut>(
    name: impl Into<String>,
    description: impl Into<String>,
    input_schema: Value,
    handler: F,
) -> Arc<dyn BetaTool>
where
    F: Fn(Value) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = ToolResult<Value>> + Send + 'static,
{
    Arc::new(DynamicTool::new(
        name,
        description,
        input_schema,
        Arc::new(move |input| Box::pin(handler(input))),
    ))
}

pub fn new_typed_tool<T, F, Fut>(
    name: impl Into<String>,
    description: impl Into<String>,
    input_schema: Value,
    handler: F,
) -> Arc<dyn BetaTool>
where
    T: DeserializeOwned + Send + 'static,
    F: Fn(T) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = ToolResult<Value>> + Send + 'static,
{
    Arc::new(DynamicTool::new(
        name,
        description,
        input_schema,
        Arc::new(move |input| {
            let parsed = serde_json::from_value::<T>(input)
                .map_err(|err| ToolError::InvalidInput(err.to_string()));
            match parsed {
                Ok(value) => Box::pin(handler(value)),
                Err(err) => Box::pin(async move { Err(err) }),
            }
        }),
    ))
}

/// Create a tool from raw JSON schema bytes and a handler function.
/// This mirrors Go's `NewBetaToolFromBytes`.
pub fn new_tool_from_bytes(
    name: impl Into<String>,
    description: impl Into<String>,
    schema_bytes: &[u8],
    handler: impl Fn(serde_json::Value) -> ToolFuture + Send + Sync + 'static,
) -> Result<Box<dyn BetaTool>, ToolError> {
    let schema: serde_json::Value =
        serde_json::from_slice(schema_bytes).map_err(|e| ToolError::SchemaError(e.to_string()))?;
    Ok(Box::new(DynamicTool {
        name: name.into(),
        description: description.into(),
        input_schema: schema,
        handler: Arc::new(handler),
    }))
}
