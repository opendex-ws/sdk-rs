pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Option_ {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    /// address of the developer associated with the returned token statistics and token list.
    #[serde(rename = "devAddress")]
    pub dev_address: Address,
    /// Aggregate statistics for the developer's associated tokens.
    pub stats: DevTokensStats,
    /// Token summaries and market data for the developer's tokens on the requested chain whose pairs have no migration target, ordered by creation time descending and then token address descending. Each page contains at most 20 items; use `nextCursor` and `prevCursor` to navigate. Tokens without an available pair summary are omitted. The enclosing response may be `null`; on a cursor request, a non-`null` response may contain an empty array.
    pub tokens: Vec<DevTokenItem>,
}

impl Option_ {
    pub fn builder() -> Option_Builder {
        <Option_Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct Option_Builder {
    cursor_pagination_fields: Option<CursorPagination>,
    dev_address: Option<Address>,
    stats: Option<DevTokensStats>,
    tokens: Option<Vec<DevTokenItem>>,
}

impl Option_Builder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn dev_address(mut self, value: Address) -> Self {
        self.dev_address = Some(value);
        self
    }

    pub fn stats(mut self, value: DevTokensStats) -> Self {
        self.stats = Some(value);
        self
    }

    pub fn tokens(mut self, value: Vec<DevTokenItem>) -> Self {
        self.tokens = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Option_`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](Option_Builder::cursor_pagination_fields)
    /// - [`dev_address`](Option_Builder::dev_address)
    /// - [`stats`](Option_Builder::stats)
    /// - [`tokens`](Option_Builder::tokens)
    pub fn build(self) -> Result<Option_, BuildError> {
        Ok(Option_ {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            dev_address: self
                .dev_address
                .ok_or_else(|| BuildError::missing_field("dev_address"))?,
            stats: self
                .stats
                .ok_or_else(|| BuildError::missing_field("stats"))?,
            tokens: self
                .tokens
                .ok_or_else(|| BuildError::missing_field("tokens"))?,
        })
    }
}
