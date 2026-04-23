pub mod jsonl;
pub mod sse;

pub use jsonl::{JsonlAdapter, JsonlError};
pub use sse::{SseAdapter, SseError, SseEvent};

use std::collections::HashMap;
use std::pin::Pin;
use std::sync::{Arc, OnceLock, RwLock};

use futures::Stream;

/// A factory that creates a line/event stream from an HTTP response.
pub type DecoderFactory = Arc<
    dyn Fn(
            reqwest::Response,
        )
            -> Pin<Box<dyn Stream<Item = Result<String, crate::streaming::sse::SseError>> + Send>>
        + Send
        + Sync,
>;

fn decoder_registry() -> &'static RwLock<HashMap<String, DecoderFactory>> {
    static REGISTRY: OnceLock<RwLock<HashMap<String, DecoderFactory>>> = OnceLock::new();
    REGISTRY.get_or_init(|| RwLock::new(HashMap::new()))
}

/// Register a custom decoder for a specific content-type.
/// When a streaming response is received with this content-type,
/// the registered factory will be used instead of the default SSE decoder.
pub fn register_decoder(content_type: impl Into<String>, factory: DecoderFactory) {
    let mut registry = decoder_registry()
        .write()
        .unwrap_or_else(|e| e.into_inner());
    registry.insert(content_type.into(), factory);
}

/// Look up a decoder factory for the given content-type.
pub fn get_decoder_factory(content_type: &str) -> Option<DecoderFactory> {
    let registry = decoder_registry().read().unwrap_or_else(|e| e.into_inner());
    registry.get(content_type).cloned()
}
