#![allow(dead_code)]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use futures::StreamExt;

#[path = "../src/pagination/cursor_page.rs"]
mod cursor_page;
#[path = "../src/pagination/page.rs"]
mod page;
#[path = "../src/pagination/token_page.rs"]
mod token_page;

#[tokio::test]
async fn page_stream_fetches_next_page() {
    let fetcher: page::PageFetcher<i32, String> = Arc::new(|cursor: String| {
        Box::pin(async move {
            if cursor == "next" {
                Ok(Some(page::Page::new(vec![3, 4]).with_cursor(false, None)))
            } else {
                Ok(None)
            }
        })
    });

    let page = page::Page::new(vec![1, 2])
        .with_cursor(true, Some("next".to_string()))
        .with_fetcher(fetcher);

    let collected = page.into_stream().collect::<Vec<_>>().await;
    let values = collected
        .into_iter()
        .filter_map(Result::ok)
        .collect::<Vec<_>>();
    assert_eq!(values, vec![1, 2, 3, 4]);
}

#[tokio::test]
async fn token_and_cursor_pages_expose_next() {
    let token_page = token_page::TokenPage::new(vec![1]).with_token(Some("t1".to_string()));
    let cursor_page = cursor_page::CursorPage::new(vec![2]).with_cursor(Some("c1".to_string()));

    assert_eq!(token_page.next_page_token.as_deref(), Some("t1"));
    assert_eq!(cursor_page.next_cursor.as_deref(), Some("c1"));
}

#[tokio::test]
async fn page_next_page_fetches_manually_when_available() {
    let call_count = Arc::new(AtomicUsize::new(0));
    let call_count_for_fetcher = Arc::clone(&call_count);
    let fetcher: page::PageFetcher<i32, String> = Arc::new(move |cursor: String| {
        let call_count = Arc::clone(&call_count_for_fetcher);
        Box::pin(async move {
            call_count.fetch_add(1, Ordering::SeqCst);
            if cursor == "next" {
                Ok(Some(page::Page::new(vec![10]).with_cursor(false, None)))
            } else {
                Ok(None)
            }
        })
    });

    let page = page::Page::new(vec![1, 2])
        .with_cursor(true, Some("next".to_string()))
        .with_fetcher(fetcher);

    let next = page
        .next_page()
        .await
        .expect("next page fetch should succeed");
    let next_values = next.map(|p| p.data).unwrap_or_default();

    assert_eq!(next_values, vec![10]);
    assert_eq!(call_count.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn page_next_page_returns_none_when_no_next_is_available() {
    let call_count = Arc::new(AtomicUsize::new(0));
    let call_count_for_fetcher = Arc::clone(&call_count);
    let fetcher: page::PageFetcher<i32, String> = Arc::new(move |_cursor: String| {
        let call_count = Arc::clone(&call_count_for_fetcher);
        Box::pin(async move {
            call_count.fetch_add(1, Ordering::SeqCst);
            Ok(Some(page::Page::new(vec![99]).with_cursor(false, None)))
        })
    });

    let no_more = page::Page::new(vec![1])
        .with_cursor(false, Some("next".to_string()))
        .with_fetcher(Arc::clone(&fetcher));
    let missing_cursor = page::Page::new(vec![1])
        .with_cursor(true, None)
        .with_fetcher(fetcher);

    let no_more_next = no_more
        .next_page()
        .await
        .expect("no-more page should return without an error");
    let missing_cursor_next = missing_cursor
        .next_page()
        .await
        .expect("missing-cursor page should return without an error");

    assert!(no_more_next.is_none());
    assert!(missing_cursor_next.is_none());
    assert_eq!(call_count.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn page_empty_data_does_not_fetch_next_page() {
    let call_count = Arc::new(AtomicUsize::new(0));
    let call_count_for_fetcher = Arc::clone(&call_count);
    let fetcher: page::PageFetcher<i32, String> = Arc::new(move |_cursor: String| {
        let call_count = Arc::clone(&call_count_for_fetcher);
        Box::pin(async move {
            call_count.fetch_add(1, Ordering::SeqCst);
            Ok(Some(page::Page::new(vec![5]).with_cursor(false, None)))
        })
    });

    let page = page::Page::new(Vec::<i32>::new())
        .with_cursor(true, Some("next".to_string()))
        .with_fetcher(fetcher);

    let next = page
        .next_page()
        .await
        .expect("empty page should not error when fetching next");

    assert!(next.is_none());
    assert_eq!(call_count.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn page_stream_does_not_auto_fetch_from_empty_page() {
    let call_count = Arc::new(AtomicUsize::new(0));
    let call_count_for_fetcher = Arc::clone(&call_count);
    let fetcher: page::PageFetcher<i32, String> = Arc::new(move |_cursor: String| {
        let call_count = Arc::clone(&call_count_for_fetcher);
        Box::pin(async move {
            call_count.fetch_add(1, Ordering::SeqCst);
            Ok(Some(page::Page::new(vec![7]).with_cursor(false, None)))
        })
    });

    let page = page::Page::new(Vec::<i32>::new())
        .with_cursor(true, Some("next".to_string()))
        .with_fetcher(fetcher);

    let values = page.into_stream().collect::<Vec<_>>().await;

    assert!(values.is_empty());
    assert_eq!(call_count.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn token_and_cursor_pages_follow_manual_next_behavior() {
    let token_fetch_count = Arc::new(AtomicUsize::new(0));
    let token_fetch_count_for_fetcher = Arc::clone(&token_fetch_count);
    let token_fetcher: page::PageFetcher<i32, String> = Arc::new(move |cursor: String| {
        let fetch_count = Arc::clone(&token_fetch_count_for_fetcher);
        Box::pin(async move {
            fetch_count.fetch_add(1, Ordering::SeqCst);
            if cursor == "t1" {
                Ok(Some(page::Page::new(vec![3]).with_cursor(false, None)))
            } else {
                Ok(None)
            }
        })
    });

    let cursor_fetch_count = Arc::new(AtomicUsize::new(0));
    let cursor_fetch_count_for_fetcher = Arc::clone(&cursor_fetch_count);
    let cursor_fetcher: page::PageFetcher<i32, String> = Arc::new(move |cursor: String| {
        let fetch_count = Arc::clone(&cursor_fetch_count_for_fetcher);
        Box::pin(async move {
            fetch_count.fetch_add(1, Ordering::SeqCst);
            if cursor == "c1" {
                Ok(Some(page::Page::new(vec![4]).with_cursor(false, None)))
            } else {
                Ok(None)
            }
        })
    });

    let token_page = token_page::TokenPage::new(vec![1])
        .with_token(Some("t1".to_string()))
        .with_fetcher(token_fetcher);
    let cursor_page = cursor_page::CursorPage::new(vec![2])
        .with_cursor(Some("c1".to_string()))
        .with_fetcher(cursor_fetcher);

    let token_next = token_page
        .next_page()
        .await
        .expect("token page next fetch should succeed");
    let cursor_next = cursor_page
        .next_page()
        .await
        .expect("cursor page next fetch should succeed");

    assert_eq!(token_next.map(|p| p.page.data).unwrap_or_default(), vec![3]);
    assert_eq!(
        cursor_next.map(|p| p.page.data).unwrap_or_default(),
        vec![4]
    );
    assert_eq!(token_fetch_count.load(Ordering::SeqCst), 1);
    assert_eq!(cursor_fetch_count.load(Ordering::SeqCst), 1);

    let no_next_token = token_page::TokenPage::new(vec![1]).with_token(None);
    let no_next_cursor = cursor_page::CursorPage::new(vec![2]).with_cursor(None);

    assert!(no_next_token
        .next_page()
        .await
        .expect("token page without token should not error")
        .is_none());
    assert!(no_next_cursor
        .next_page()
        .await
        .expect("cursor page without cursor should not error")
        .is_none());
}

#[test]
fn list_params_encode_limit_before_and_after_aliases() {
    let params = page::ListParams::new()
        .with_limit(10)
        .with_before_id("item_before")
        .with_cursor("item_after_via_cursor");
    let encoded = params.query_pairs();

    assert_eq!(
        encoded,
        vec![
            ("limit".to_string(), "10".to_string()),
            ("before_id".to_string(), "item_before".to_string()),
            ("after_id".to_string(), "item_after_via_cursor".to_string())
        ]
    );
}

#[test]
fn list_params_resolve_direction_and_next_cursor() {
    let backward = page::ListParams::new().with_before_id("item_6");
    let forward = page::ListParams::new().with_token("item_2");

    assert_eq!(
        backward.next_cursor(Some("item_5"), Some("item_4")),
        Some("item_5".to_string())
    );
    assert_eq!(
        forward.next_cursor(Some("item_5"), Some("item_4")),
        Some("item_4".to_string())
    );

    let backward_next = backward.with_next_cursor("item_5");
    let forward_next = forward.with_next_cursor("item_3");

    assert_eq!(backward_next.before_id.as_deref(), Some("item_5"));
    assert_eq!(backward_next.effective_after_id(), None);
    assert_eq!(forward_next.before_id, None);
    assert_eq!(forward_next.effective_after_id(), Some("item_3"));
}
