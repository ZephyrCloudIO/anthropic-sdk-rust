use std::error::Error;
use std::fmt::{Display, Formatter};
use std::marker::PhantomData;
use std::task::{Context, Poll};

use futures::Stream;
use serde::de::DeserializeOwned;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SseEvent {
    pub event: Option<String>,
    pub data: String,
    pub id: Option<String>,
}

#[derive(Debug)]
pub enum SseError {
    Source(String),
    Json(serde_json::Error),
}

impl Display for SseError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Source(msg) => write!(f, "sse source error: {msg}"),
            Self::Json(err) => write!(f, "sse json decode error: {err}"),
        }
    }
}

impl Error for SseError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Source(_) => None,
            Self::Json(err) => Some(err),
        }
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
        match std::pin::Pin::new(&mut this.inner).poll_next(cx) {
            Poll::Ready(Some(Ok(event))) => match serde_json::from_str::<T>(&event.data) {
                Ok(parsed) => Poll::Ready(Some(Ok(parsed))),
                Err(err) => Poll::Ready(Some(Err(SseError::Json(err)))),
            },
            Poll::Ready(Some(Err(err))) => Poll::Ready(Some(Err(err))),
            Poll::Ready(None) => Poll::Ready(None),
            Poll::Pending => Poll::Pending,
        }
    }
}
