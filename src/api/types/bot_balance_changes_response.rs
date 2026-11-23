pub use crate::prelude::*;

/// A cursor-paginated response containing bot balance changes and cursors for navigating the returned result window.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BotBalanceChangesResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    /// Bot balance changes included in this response page or live-cursor window.
    #[serde(rename = "balanceChanges")]
    pub balance_changes: Vec<BotBalanceChange>,
    /// Total number of items across every page for the same filters.
    #[serde(rename = "totalCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
}

impl BotBalanceChangesResponse {
    pub fn builder() -> BotBalanceChangesResponseBuilder {
        <BotBalanceChangesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotBalanceChangesResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    balance_changes: Option<Vec<BotBalanceChange>>,
    total_count: Option<i64>,
}

impl BotBalanceChangesResponseBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn balance_changes(mut self, value: Vec<BotBalanceChange>) -> Self {
        self.balance_changes = Some(value);
        self
    }

    pub fn total_count(mut self, value: i64) -> Self {
        self.total_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotBalanceChangesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](BotBalanceChangesResponseBuilder::cursor_pagination_fields)
    /// - [`balance_changes`](BotBalanceChangesResponseBuilder::balance_changes)
    pub fn build(self) -> Result<BotBalanceChangesResponse, BuildError> {
        Ok(BotBalanceChangesResponse {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            balance_changes: self
                .balance_changes
                .ok_or_else(|| BuildError::missing_field("balance_changes"))?,
            total_count: self.total_count,
        })
    }
}
