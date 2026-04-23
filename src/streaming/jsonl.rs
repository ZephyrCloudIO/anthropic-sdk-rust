use std::error::Error;
use std::fmt::{Display, Formatter};
use std::marker::PhantomData;
use std::task::{Context, Poll};

use futures::Stream;
use serde::de::DeserializeOwned;

#[derive(Debug)]
#[non_exhaustive]
pub enum JsonlError {
    Source(String),
    Json(serde_json::Error),
}

impl Display for JsonlError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Source(msg) => write!(f, "jsonl source error: {msg}"),
            Self::Json(err) => write!(f, "jsonl decode error: {err}"),
        }
    }
}

impl Error for JsonlError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Source(_) => None,
            Self::Json(err) => Some(err),
        }
    }
}

pub struct JsonlAdapter<S, E, T>
where
    S: Stream<Item = Result<String, E>> + Unpin,
{
    source: S,
    _marker: PhantomData<(E, T)>,
}

impl<S, E, T> Unpin for JsonlAdapter<S, E, T> where S: Stream<Item = Result<String, E>> + Unpin {}

impl<S, E, T> JsonlAdapter<S, E, T>
where
    S: Stream<Item = Result<String, E>> + Unpin,
{
    pub fn new(source: S) -> Self {
        Self {
            source,
            _marker: PhantomData,
        }
    }
}

impl<S, E, T> Stream for JsonlAdapter<S, E, T>
where
    S: Stream<Item = Result<String, E>> + Unpin,
    E: Display,
    T: DeserializeOwned,
{
    type Item = Result<T, JsonlError>;

    fn poll_next(self: std::pin::Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        loop {
            match std::pin::Pin::new(&mut this.source).poll_next(cx) {
                Poll::Ready(Some(Ok(line))) => {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    return Poll::Ready(Some(match serde_json::from_str::<T>(trimmed) {
                        Ok(value) => Ok(value),
                        Err(err) => Err(JsonlError::Json(err)),
                    }));
                }
                Poll::Ready(Some(Err(err))) => {
                    return Poll::Ready(Some(Err(JsonlError::Source(err.to_string()))));
                }
                Poll::Ready(None) => return Poll::Ready(None),
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}
