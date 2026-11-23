pub use crate::prelude::*;

/// Paginated response containing the developer address, associated token results, aggregate statistics, and pagination metadata for navigating the result set.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct DevTokensResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    /// address of the developer whose token results are returned.
    #[serde(rename = "devAddress")]
    pub dev_address: Address,
    /// Statistics across all the developer's tokens, not just this page.
    pub stats: DevTokensStats,
    /// Paginated array of token results associated with the developer address.
    pub tokens: Vec<DevTokenItem>,
}

impl DevTokensResponse {
    pub fn builder() -> DevTokensResponseBuilder {
        <DevTokensResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DevTokensResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    dev_address: Option<Address>,
    stats: Option<DevTokensStats>,
    tokens: Option<Vec<DevTokenItem>>,
}

impl DevTokensResponseBuilder {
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

    /// Consumes the builder and constructs a [`DevTokensResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](DevTokensResponseBuilder::cursor_pagination_fields)
    /// - [`dev_address`](DevTokensResponseBuilder::dev_address)
    /// - [`stats`](DevTokensResponseBuilder::stats)
    /// - [`tokens`](DevTokensResponseBuilder::tokens)
    pub fn build(self) -> Result<DevTokensResponse, BuildError> {
        Ok(DevTokensResponse {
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
