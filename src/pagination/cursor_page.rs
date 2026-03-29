use super::page::{Page, PageFetcher, PageItemStream, PageResult};

#[derive(Clone, Debug)]
pub struct CursorPage<T>
where
    T: Send + 'static,
{
    pub page: Page<T, String>,
    pub next_cursor: Option<String>,
}

impl<T> CursorPage<T>
where
    T: Send + 'static,
{
    pub fn new(data: Vec<T>) -> Self {
        Self {
            page: Page::new(data),
            next_cursor: None,
        }
    }

    pub fn with_cursor(mut self, next_cursor: Option<String>) -> Self {
        self.next_cursor = next_cursor.clone();
        self.page = self.page.with_cursor(next_cursor.is_some(), next_cursor);
        self
    }

    pub fn with_fetcher(mut self, fetcher: PageFetcher<T, String>) -> Self {
        self.page = self.page.with_fetcher(fetcher);
        self
    }

    pub async fn next_page(&self) -> PageResult<Option<CursorPage<T>>> {
        self.page
            .next_page()
            .await
            .map(|next| next.map(Self::from_page))
    }

    pub fn into_stream(self) -> PageItemStream<T, String> {
        self.page.into_stream()
    }

    fn from_page(page: Page<T, String>) -> Self {
        let next_cursor = page.next.clone();
        Self { page, next_cursor }
    }
}
