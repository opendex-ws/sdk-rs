pub use crate::prelude::*;

/// Query parameters for polymarket_trades
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PolymarketTradesQueryRequest {
    /// `next_cursor` of the previous page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// 1 to 100. Default 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl PolymarketTradesQueryRequest {
    pub fn builder() -> PolymarketTradesQueryRequestBuilder {
        <PolymarketTradesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketTradesQueryRequestBuilder {
    cursor: Option<String>,
    limit: Option<i64>,
}

impl PolymarketTradesQueryRequestBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PolymarketTradesQueryRequest`].
    pub fn build(self) -> Result<PolymarketTradesQueryRequest, BuildError> {
        Ok(PolymarketTradesQueryRequest {
            cursor: self.cursor,
            limit: self.limit,
        })
    }
}

