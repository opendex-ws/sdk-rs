pub use crate::prelude::*;

/// Cursor-paginated response containing the currently active trades.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ActiveTradesResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    /// Total trades with `ACTIVE` status (tokens held) across every page.
    #[serde(rename = "totalActiveCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_active_count: Option<i64>,
    /// Total number of items across every page for the same filters.
    #[serde(rename = "totalCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
    /// Total trades with `PENDING` status (no confirmed tokens held yet)
    /// across every page.
    #[serde(rename = "totalPendingCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_pending_count: Option<i64>,
    /// Active trades returned on the current page.
    pub trades: Vec<ActiveTrade>,
}

impl ActiveTradesResponse {
    pub fn builder() -> ActiveTradesResponseBuilder {
        <ActiveTradesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ActiveTradesResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    total_active_count: Option<i64>,
    total_count: Option<i64>,
    total_pending_count: Option<i64>,
    trades: Option<Vec<ActiveTrade>>,
}

impl ActiveTradesResponseBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn total_active_count(mut self, value: i64) -> Self {
        self.total_active_count = Some(value);
        self
    }

    pub fn total_count(mut self, value: i64) -> Self {
        self.total_count = Some(value);
        self
    }

    pub fn total_pending_count(mut self, value: i64) -> Self {
        self.total_pending_count = Some(value);
        self
    }

    pub fn trades(mut self, value: Vec<ActiveTrade>) -> Self {
        self.trades = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ActiveTradesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](ActiveTradesResponseBuilder::cursor_pagination_fields)
    /// - [`trades`](ActiveTradesResponseBuilder::trades)
    pub fn build(self) -> Result<ActiveTradesResponse, BuildError> {
        Ok(ActiveTradesResponse {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            total_active_count: self.total_active_count,
            total_count: self.total_count,
            total_pending_count: self.total_pending_count,
            trades: self
                .trades
                .ok_or_else(|| BuildError::missing_field("trades"))?,
        })
    }
}
