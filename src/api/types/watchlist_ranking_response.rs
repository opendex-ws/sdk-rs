pub use crate::prelude::*;

/// A cursor-paginated collection of watchlist ranking items for the requested source category and timeframe. When `nextCursor` is present, use it to request the next page.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WatchlistRankingResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    /// Ranked sources, sorted by `rankBy` and `orderBy`.
    pub items: Vec<WatchlistRankItem>,
}

impl WatchlistRankingResponse {
    pub fn builder() -> WatchlistRankingResponseBuilder {
        <WatchlistRankingResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistRankingResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    items: Option<Vec<WatchlistRankItem>>,
}

impl WatchlistRankingResponseBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<WatchlistRankItem>) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistRankingResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](WatchlistRankingResponseBuilder::cursor_pagination_fields)
    /// - [`items`](WatchlistRankingResponseBuilder::items)
    pub fn build(self) -> Result<WatchlistRankingResponse, BuildError> {
        Ok(WatchlistRankingResponse {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            items: self
                .items
                .ok_or_else(|| BuildError::missing_field("items"))?,
        })
    }
}
