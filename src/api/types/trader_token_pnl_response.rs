pub use crate::prelude::*;

/// Paginated per-token PnL results for a trader, including the trader snapshot for the selected time range, the current page of token PnL entries, and opaque pagination cursors.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TraderTokenPnlResponse {
    #[serde(flatten)]
    pub trader_token_pnl_snapshot_fields: TraderTokenPnlSnapshot,
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    /// Token positions on this page.
    pub items: Vec<TraderTokenPnlItem>,
}

impl TraderTokenPnlResponse {
    pub fn builder() -> TraderTokenPnlResponseBuilder {
        <TraderTokenPnlResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TraderTokenPnlResponseBuilder {
    trader_token_pnl_snapshot_fields: Option<TraderTokenPnlSnapshot>,
    cursor_pagination_fields: Option<CursorPagination>,
    items: Option<Vec<TraderTokenPnlItem>>,
}

impl TraderTokenPnlResponseBuilder {
    pub fn trader_token_pnl_snapshot_fields(mut self, value: TraderTokenPnlSnapshot) -> Self {
        self.trader_token_pnl_snapshot_fields = Some(value);
        self
    }

    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<TraderTokenPnlItem>) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TraderTokenPnlResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trader_token_pnl_snapshot_fields`](TraderTokenPnlResponseBuilder::trader_token_pnl_snapshot_fields)
    /// - [`cursor_pagination_fields`](TraderTokenPnlResponseBuilder::cursor_pagination_fields)
    /// - [`items`](TraderTokenPnlResponseBuilder::items)
    pub fn build(self) -> Result<TraderTokenPnlResponse, BuildError> {
        Ok(TraderTokenPnlResponse {
            trader_token_pnl_snapshot_fields: self
                .trader_token_pnl_snapshot_fields
                .ok_or_else(|| BuildError::missing_field("trader_token_pnl_snapshot_fields"))?,
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            items: self
                .items
                .ok_or_else(|| BuildError::missing_field("items"))?,
        })
    }
}
