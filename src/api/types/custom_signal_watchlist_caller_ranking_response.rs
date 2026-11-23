pub use crate::prelude::*;

/// Zero or one ranking item for the requested caller. Filters and pagination apply and can produce an empty items array.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CustomSignalWatchlistCallerRankingResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    pub items: Vec<CustomSignalWatchlistRankItem>,
}

impl CustomSignalWatchlistCallerRankingResponse {
    pub fn builder() -> CustomSignalWatchlistCallerRankingResponseBuilder {
        <CustomSignalWatchlistCallerRankingResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalWatchlistCallerRankingResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    items: Option<Vec<CustomSignalWatchlistRankItem>>,
}

impl CustomSignalWatchlistCallerRankingResponseBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<CustomSignalWatchlistRankItem>) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalWatchlistCallerRankingResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](CustomSignalWatchlistCallerRankingResponseBuilder::cursor_pagination_fields)
    /// - [`items`](CustomSignalWatchlistCallerRankingResponseBuilder::items)
    pub fn build(self) -> Result<CustomSignalWatchlistCallerRankingResponse, BuildError> {
        Ok(CustomSignalWatchlistCallerRankingResponse {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            items: self
                .items
                .ok_or_else(|| BuildError::missing_field("items"))?,
        })
    }
}
