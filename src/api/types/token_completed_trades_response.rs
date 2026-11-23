pub use crate::prelude::*;

/// A cursor-paginated list of completed trade records for the requested token and chain.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenCompletedTradesResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    /// Total number of items across every page for the same filters.
    #[serde(rename = "totalCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
    /// Completed trades for this token, on this page.
    pub trades: Vec<CompletedTrade>,
}

impl TokenCompletedTradesResponse {
    pub fn builder() -> TokenCompletedTradesResponseBuilder {
        <TokenCompletedTradesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenCompletedTradesResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    total_count: Option<i64>,
    trades: Option<Vec<CompletedTrade>>,
}

impl TokenCompletedTradesResponseBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn total_count(mut self, value: i64) -> Self {
        self.total_count = Some(value);
        self
    }

    pub fn trades(mut self, value: Vec<CompletedTrade>) -> Self {
        self.trades = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenCompletedTradesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](TokenCompletedTradesResponseBuilder::cursor_pagination_fields)
    /// - [`trades`](TokenCompletedTradesResponseBuilder::trades)
    pub fn build(self) -> Result<TokenCompletedTradesResponse, BuildError> {
        Ok(TokenCompletedTradesResponse {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            total_count: self.total_count,
            trades: self
                .trades
                .ok_or_else(|| BuildError::missing_field("trades"))?,
        })
    }
}
