pub use crate::prelude::*;

/// Up to 15 ranked callers from the requested integration. Empty when no callers match the selected timeframe, filters, and page.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CustomSignalWatchlistRankingResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    pub items: Vec<CustomSignalWatchlistRankItem>,
}

impl CustomSignalWatchlistRankingResponse {
    pub fn builder() -> CustomSignalWatchlistRankingResponseBuilder {
        <CustomSignalWatchlistRankingResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalWatchlistRankingResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    items: Option<Vec<CustomSignalWatchlistRankItem>>,
}

impl CustomSignalWatchlistRankingResponseBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<CustomSignalWatchlistRankItem>) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalWatchlistRankingResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](CustomSignalWatchlistRankingResponseBuilder::cursor_pagination_fields)
    /// - [`items`](CustomSignalWatchlistRankingResponseBuilder::items)
    pub fn build(self) -> Result<CustomSignalWatchlistRankingResponse, BuildError> {
        Ok(CustomSignalWatchlistRankingResponse {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            items: self
                .items
                .ok_or_else(|| BuildError::missing_field("items"))?,
        })
    }
}
