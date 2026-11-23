pub use crate::prelude::*;

/// A page of at most 20 custom-signal calls, ordered by acceptance time descending, then call UUID descending. Cursor snapshots expire 120 seconds after creation. Restart without a cursor after expiry.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CustomSignalWatchlistFeedResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    /// Custom-signal calls included in this page.
    pub items: Vec<CustomSignalWatchlistCallItem>,
}

impl CustomSignalWatchlistFeedResponse {
    pub fn builder() -> CustomSignalWatchlistFeedResponseBuilder {
        <CustomSignalWatchlistFeedResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalWatchlistFeedResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    items: Option<Vec<CustomSignalWatchlistCallItem>>,
}

impl CustomSignalWatchlistFeedResponseBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<CustomSignalWatchlistCallItem>) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalWatchlistFeedResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](CustomSignalWatchlistFeedResponseBuilder::cursor_pagination_fields)
    /// - [`items`](CustomSignalWatchlistFeedResponseBuilder::items)
    pub fn build(self) -> Result<CustomSignalWatchlistFeedResponse, BuildError> {
        Ok(CustomSignalWatchlistFeedResponse {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            items: self
                .items
                .ok_or_else(|| BuildError::missing_field("items"))?,
        })
    }
}
