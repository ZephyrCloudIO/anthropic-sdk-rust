use std::error::Error;
use std::fmt::{Display, Formatter};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use futures::Stream;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PaginationDirection {
    BeforeID,
    AfterID,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListParams {
    pub limit: Option<u32>,
    pub before_id: Option<String>,
    pub after_id: Option<String>,
    pub cursor: Option<String>,
    pub page_token: Option<String>,
}

impl ListParams {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn with_before_id(mut self, before_id: impl Into<String>) -> Self {
        self.before_id = Some(before_id.into());
        self
    }

    pub fn with_after_id(mut self, after_id: impl Into<String>) -> Self {
        self.after_id = Some(after_id.into());
        self
    }

    pub fn with_cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    pub fn with_page_token(mut self, page_token: impl Into<String>) -> Self {
        self.page_token = Some(page_token.into());
        self
    }

    pub fn with_token(self, token: impl Into<String>) -> Self {
        self.with_page_token(token)
    }

    pub fn effective_after_id(&self) -> Option<&str> {
        self.after_id
            .as_deref()
            .or(self.cursor.as_deref())
            .or(self.page_token.as_deref())
    }

    pub fn direction(&self) -> PaginationDirection {
        if self.before_id.is_some() {
            PaginationDirection::BeforeID
        } else {
            PaginationDirection::AfterID
        }
    }

    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(limit) = self.limit {
            pairs.push(("limit".to_string(), limit.to_string()));
        }
        if let Some(before_id) = self.before_id.as_deref() {
            pairs.push(("before_id".to_string(), before_id.to_string()));
        }
        if let Some(after_id) = self.effective_after_id() {
            pairs.push(("after_id".to_string(), after_id.to_string()));
        }
        pairs
    }

    pub fn next_cursor(&self, first_id: Option<&str>, last_id: Option<&str>) -> Option<String> {
        match self.direction() {
            PaginationDirection::BeforeID => first_id.map(ToString::to_string),
            PaginationDirection::AfterID => last_id.map(ToString::to_string),
        }
    }

    pub fn with_next_cursor(&self, cursor: impl Into<String>) -> Self {
        let mut next = self.clone();
        let cursor = cursor.into();
        match next.direction() {
            PaginationDirection::BeforeID => {
                next.before_id = Some(cursor);
                next.after_id = None;
                next.cursor = None;
                next.page_token = None;
            }
            PaginationDirection::AfterID => {
                next.before_id = None;
                next.after_id = Some(cursor);
                next.cursor = None;
                next.page_token = None;
            }
        }
        next
    }
}

#[derive(Debug)]
#[non_exhaustive]
pub enum PageError {
    Callback(String),
}

impl Display for PageError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Callback(msg) => write!(f, "pagination callback error: {msg}"),
        }
    }
}

impl Error for PageError {}

pub type PageResult<T> = Result<T, PageError>;
pub type PageFuture<T, C> = Pin<Box<dyn Future<Output = PageResult<Option<Page<T, C>>>> + Send>>;
pub type PageFetcher<T, C> = Arc<dyn Fn(C) -> PageFuture<T, C> + Send + Sync>;

#[derive(Clone)]
pub struct Page<T, C = String>
where
    C: Clone,
{
    pub data: Vec<T>,
    pub has_more: bool,
    pub first_id: Option<String>,
    pub last_id: Option<String>,
    pub next: Option<C>,
    fetcher: Option<PageFetcher<T, C>>,
}

impl<T, C> std::fmt::Debug for Page<T, C>
where
    T: std::fmt::Debug,
    C: Clone + std::fmt::Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Page")
            .field("data", &self.data)
            .field("has_more", &self.has_more)
            .field("first_id", &self.first_id)
            .field("last_id", &self.last_id)
            .field("next", &self.next)
            .finish()
    }
}

impl<T, C> Page<T, C>
where
    C: Clone + Send + Sync + 'static,
    T: Send + 'static,
{
    pub fn new(data: Vec<T>) -> Self {
        Self {
            data,
            has_more: false,
            first_id: None,
            last_id: None,
            next: None,
            fetcher: None,
        }
    }

    pub fn with_cursor(mut self, has_more: bool, next: Option<C>) -> Self {
        self.has_more = has_more;
        self.next = next;
        self
    }

    pub fn with_ids(mut self, first_id: Option<String>, last_id: Option<String>) -> Self {
        self.first_id = first_id;
        self.last_id = last_id;
        self
    }

    pub fn with_fetcher(mut self, fetcher: PageFetcher<T, C>) -> Self {
        self.fetcher = Some(fetcher);
        self
    }

    pub async fn next_page(&self) -> PageResult<Option<Page<T, C>>> {
        if self.data.is_empty() {
            return Ok(None);
        }

        if !self.has_more {
            return Ok(None);
        }

        let next = match self.next.clone() {
            Some(cursor) => cursor,
            None => return Ok(None),
        };

        match &self.fetcher {
            Some(fetcher) => fetcher(next).await,
            None => Ok(None),
        }
    }

    pub fn into_stream(self) -> PageItemStream<T, C> {
        PageItemStream::new(self)
    }
}

pub struct PageItemStream<T, C>
where
    C: Clone,
{
    current_page: Option<Page<T, C>>,
    idx: usize,
    pending: Option<PageFuture<T, C>>,
    yielded_from_current_page: bool,
}

impl<T, C> PageItemStream<T, C>
where
    C: Clone + Send + Sync + 'static,
    T: Send + 'static,
{
    pub fn new(page: Page<T, C>) -> Self {
        Self {
            current_page: Some(page),
            idx: 0,
            pending: None,
            yielded_from_current_page: false,
        }
    }
}

impl<T, C> Stream for PageItemStream<T, C>
where
    C: Clone + Send + Sync + 'static + Unpin,
    T: Send + 'static + Unpin,
{
    type Item = PageResult<T>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        loop {
            if let Some(page) = &mut this.current_page {
                if this.idx < page.data.len() {
                    let item = page.data.remove(this.idx);
                    this.yielded_from_current_page = true;
                    return Poll::Ready(Some(Ok(item)));
                }

                if page.has_more && this.pending.is_none() {
                    if !this.yielded_from_current_page {
                        this.current_page = None;
                        return Poll::Ready(None);
                    }

                    let next = page.next.clone();
                    let fetcher = page.fetcher.clone();
                    match (next, fetcher) {
                        (Some(cursor), Some(fetcher_fn)) => {
                            this.pending = Some(fetcher_fn(cursor));
                        }
                        _ => {
                            this.current_page = None;
                            return Poll::Ready(None);
                        }
                    }
                } else if !page.has_more {
                    this.current_page = None;
                    return Poll::Ready(None);
                }
            }

            if let Some(mut pending) = this.pending.take() {
                match pending.as_mut().poll(cx) {
                    Poll::Ready(Ok(Some(next_page))) => {
                        this.current_page = Some(next_page);
                        this.idx = 0;
                        this.yielded_from_current_page = false;
                    }
                    Poll::Ready(Ok(None)) => {
                        this.current_page = None;
                        return Poll::Ready(None);
                    }
                    Poll::Ready(Err(err)) => return Poll::Ready(Some(Err(err))),
                    Poll::Pending => {
                        this.pending = Some(pending);
                        return Poll::Pending;
                    }
                }
            } else if this.current_page.is_none() {
                return Poll::Ready(None);
            }
        }
    }
}
