use std::error::Error;
use std::fmt::{Display, Formatter};
use std::marker::PhantomData;
use std::task::{Context, Poll};

use futures::Stream;
use serde::de::DeserializeOwned;

use crate::error::{ApiError, ErrorDetail};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SseEvent {
    pub event: Option<String>,
    pub data: String,
    pub id: Option<String>,
}

#[derive(Debug)]
#[non_exhaustive]
pub enum SseError {
    Source(String),
    Json(serde_json::Error),
    Api(Box<ApiError>),
    ServerError(String),
}

impl Display for SseError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Source(msg) => write!(f, "sse source error: {msg}"),
            Self::Json(err) => write!(f, "sse json decode error: {err}"),
            Self::Api(err) => write!(f, "{err}"),
            Self::ServerError(msg) => write!(f, "sse server error: {msg}"),
        }
    }
}

impl Error for SseError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Source(_) | Self::ServerError(_) => None,
            Self::Json(err) => Some(err),
            Self::Api(err) => Some(err),
        }
    }
}

#[derive(serde::Deserialize)]
struct ApiErrorEnvelope {
    error: ErrorDetail,
}

fn sse_error_event(data: &str) -> SseError {
    match serde_json::from_str::<ApiErrorEnvelope>(data) {
        Ok(envelope) => SseError::Api(Box::new(ApiError::new(200, None, envelope.error))),
        Err(_) => SseError::ServerError(data.to_owned()),
    }
}

pub struct SseAdapter<S, E>
where
    S: Stream<Item = Result<String, E>> + Unpin,
{
    source: S,
    event_type: Option<String>,
    event_id: Option<String>,
    data_lines: Vec<String>,
    done: bool,
    _error: PhantomData<E>,
}

impl<S, E> Unpin for SseAdapter<S, E> where S: Stream<Item = Result<String, E>> + Unpin {}

impl<S, E> SseAdapter<S, E>
where
    S: Stream<Item = Result<String, E>> + Unpin,
{
    pub fn new(source: S) -> Self {
        Self {
            source,
            event_type: None,
            event_id: None,
            data_lines: Vec::new(),
            done: false,
            _error: PhantomData,
        }
    }

    fn push_line(&mut self, line: &str) {
        if line.is_empty() {
            return;
        }

        if line.starts_with(':') {
            return;
        }

        let mut parts = line.splitn(2, ':');
        let field = parts.next().unwrap_or_default();
        let raw_value = parts.next().unwrap_or_default();
        let value = raw_value.strip_prefix(' ').unwrap_or(raw_value);

        match field {
            "event" => self.event_type = Some(value.to_owned()),
            "data" => self.data_lines.push(value.to_owned()),
            "id" => self.event_id = Some(value.to_owned()),
            _ => {}
        }
    }

    fn build_event(&mut self) -> Option<SseEvent> {
        let event = self.event_type.take();
        if self.data_lines.is_empty() {
            return None;
        }

        let data = self.data_lines.join("\n");
        self.data_lines.clear();

        Some(SseEvent {
            event,
            data,
            id: self.event_id.clone(),
        })
    }

    pub fn into_json<T>(self) -> SseJsonAdapter<S, E, T>
    where
        T: DeserializeOwned,
    {
        SseJsonAdapter {
            inner: self,
            _marker: PhantomData,
        }
    }
}

impl<S, E> Stream for SseAdapter<S, E>
where
    S: Stream<Item = Result<String, E>> + Unpin,
    E: Display,
{
    type Item = Result<SseEvent, SseError>;

    fn poll_next(self: std::pin::Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        loop {
            if this.done {
                return Poll::Ready(None);
            }

            match std::pin::Pin::new(&mut this.source).poll_next(cx) {
                Poll::Ready(Some(Ok(line))) => {
                    let normalized = line.strip_suffix('\r').unwrap_or(line.as_str());
                    if normalized.is_empty() {
                        if let Some(event) = this.build_event() {
                            return Poll::Ready(Some(Ok(event)));
                        }
                        continue;
                    }
                    this.push_line(normalized);
                }
                Poll::Ready(Some(Err(err))) => {
                    this.done = true;
                    return Poll::Ready(Some(Err(SseError::Source(err.to_string()))));
                }
                Poll::Ready(None) => {
                    this.done = true;
                    if let Some(event) = this.build_event() {
                        return Poll::Ready(Some(Ok(event)));
                    }
                    return Poll::Ready(None);
                }
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}

pub struct SseJsonAdapter<S, E, T>
where
    S: Stream<Item = Result<String, E>> + Unpin,
{
    inner: SseAdapter<S, E>,
    _marker: PhantomData<T>,
}

impl<S, E, T> Unpin for SseJsonAdapter<S, E, T> where S: Stream<Item = Result<String, E>> + Unpin {}

impl<S, E, T> Stream for SseJsonAdapter<S, E, T>
where
    S: Stream<Item = Result<String, E>> + Unpin,
    E: Display,
    T: DeserializeOwned,
{
    type Item = Result<T, SseError>;

    fn poll_next(self: std::pin::Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        loop {
            match std::pin::Pin::new(&mut this.inner).poll_next(cx) {
                Poll::Ready(Some(Ok(event))) => {
                    // Skip ping events
                    if event.event.as_deref() == Some("ping") {
                        continue;
                    }
                    // Convert error events to stream errors
                    if event.event.as_deref() == Some("error") {
                        return Poll::Ready(Some(Err(sse_error_event(&event.data))));
                    }
                    // Normal event — deserialize
                    match serde_json::from_str::<T>(&event.data) {
                        Ok(parsed) => return Poll::Ready(Some(Ok(parsed))),
                        Err(err) => return Poll::Ready(Some(Err(SseError::Json(err)))),
                    }
                }
                Poll::Ready(Some(Err(err))) => return Poll::Ready(Some(Err(err))),
                Poll::Ready(None) => return Poll::Ready(None),
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}
