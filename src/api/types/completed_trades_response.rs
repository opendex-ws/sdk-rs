pub use crate::prelude::*;

/// Cursor-paginated page of completed trade records. The trades array may be empty when no matching completed trades are available.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CompletedTradesResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    /// Total number of items across every page for the same filters.
    #[serde(rename = "totalCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
    /// Completed trade records returned for the current page.
    pub trades: Vec<CompletedTrade>,
}

impl CompletedTradesResponse {
    pub fn builder() -> CompletedTradesResponseBuilder {
        <CompletedTradesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CompletedTradesResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    total_count: Option<i64>,
    trades: Option<Vec<CompletedTrade>>,
}

impl CompletedTradesResponseBuilder {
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

    /// Consumes the builder and constructs a [`CompletedTradesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](CompletedTradesResponseBuilder::cursor_pagination_fields)
    /// - [`trades`](CompletedTradesResponseBuilder::trades)
    pub fn build(self) -> Result<CompletedTradesResponse, BuildError> {
        Ok(CompletedTradesResponse {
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
