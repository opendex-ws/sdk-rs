pub use crate::prelude::*;

/// Paginated catalog response containing watchlist source records and opaque cursor fields.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WatchlistSourcesResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    /// Sources on this page. Each carries the details of its own family.
    pub sources: Vec<WatchlistSourceItem>,
    /// Total number of items across every page for the same filters.
    #[serde(rename = "totalCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
}

impl WatchlistSourcesResponse {
    pub fn builder() -> WatchlistSourcesResponseBuilder {
        <WatchlistSourcesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistSourcesResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    sources: Option<Vec<WatchlistSourceItem>>,
    total_count: Option<i64>,
}

impl WatchlistSourcesResponseBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn sources(mut self, value: Vec<WatchlistSourceItem>) -> Self {
        self.sources = Some(value);
        self
    }

    pub fn total_count(mut self, value: i64) -> Self {
        self.total_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistSourcesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](WatchlistSourcesResponseBuilder::cursor_pagination_fields)
    /// - [`sources`](WatchlistSourcesResponseBuilder::sources)
    pub fn build(self) -> Result<WatchlistSourcesResponse, BuildError> {
        Ok(WatchlistSourcesResponse {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            sources: self
                .sources
                .ok_or_else(|| BuildError::missing_field("sources"))?,
            total_count: self.total_count,
        })
    }
}
