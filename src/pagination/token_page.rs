use super::page::{Page, PageFetcher, PageItemStream, PageResult};

#[derive(Clone, Debug)]
pub struct TokenPage<T>
where
    T: Send + 'static,
{
    pub page: Page<T, String>,
    pub next_page_token: Option<String>,
}

impl<T> TokenPage<T>
where
    T: Send + 'static,
{
    pub fn new(data: Vec<T>) -> Self {
        Self {
            page: Page::new(data),
            next_page_token: None,
        }
    }

    pub fn with_token(mut self, token: Option<String>) -> Self {
        self.next_page_token = token.clone();
        self.page = self.page.with_cursor(token.is_some(), token);
        self
    }

    pub fn with_fetcher(mut self, fetcher: PageFetcher<T, String>) -> Self {
        self.page = self.page.with_fetcher(fetcher);
        self
    }

    pub async fn next_page(&self) -> PageResult<Option<TokenPage<T>>> {
        self.page
            .next_page()
            .await
            .map(|next| next.map(Self::from_page))
    }

    pub fn into_stream(self) -> PageItemStream<T, String> {
        self.page.into_stream()
    }

    fn from_page(page: Page<T, String>) -> Self {
        let next_page_token = page.next.clone();
        Self {
            page,
            next_page_token,
        }
    }
}
