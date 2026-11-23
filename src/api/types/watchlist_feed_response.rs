pub use crate::prelude::*;

/// A page of watchlist call items with server-provided opaque cursors for navigating to adjacent pages. Reuse cursors exactly as returned when requesting another page.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WatchlistFeedResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    /// Watchlist call items included in this page.
    pub items: Vec<WatchlistCallItem>,
}

impl WatchlistFeedResponse {
    pub fn builder() -> WatchlistFeedResponseBuilder {
        <WatchlistFeedResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistFeedResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    items: Option<Vec<WatchlistCallItem>>,
}

impl WatchlistFeedResponseBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<WatchlistCallItem>) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistFeedResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](WatchlistFeedResponseBuilder::cursor_pagination_fields)
    /// - [`items`](WatchlistFeedResponseBuilder::items)
    pub fn build(self) -> Result<WatchlistFeedResponse, BuildError> {
        Ok(WatchlistFeedResponse {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            items: self
                .items
                .ok_or_else(|| BuildError::missing_field("items"))?,
        })
    }
}
