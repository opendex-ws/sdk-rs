pub use crate::prelude::*;

/// Query parameters for trade_list_completed
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TradeListCompletedQueryRequest {
    /// Cursor from a previous page. Omit it for the first page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Restrict trades and totals to one chain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
}

impl TradeListCompletedQueryRequest {
    pub fn builder() -> TradeListCompletedQueryRequestBuilder {
        <TradeListCompletedQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeListCompletedQueryRequestBuilder {
    cursor: Option<String>,
    chain: Option<Chain>,
}

impl TradeListCompletedQueryRequestBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeListCompletedQueryRequest`].
    pub fn build(self) -> Result<TradeListCompletedQueryRequest, BuildError> {
        Ok(TradeListCompletedQueryRequest {
            cursor: self.cursor,
            chain: self.chain,
        })
    }
}

