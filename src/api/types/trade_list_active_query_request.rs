pub use crate::prelude::*;

/// Query parameters for trade_list_active
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TradeListActiveQueryRequest {
    /// Cursor from a previous page. Omit it for the first page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Restrict trades and totals to one chain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
}

impl TradeListActiveQueryRequest {
    pub fn builder() -> TradeListActiveQueryRequestBuilder {
        <TradeListActiveQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeListActiveQueryRequestBuilder {
    cursor: Option<String>,
    chain: Option<Chain>,
}

impl TradeListActiveQueryRequestBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeListActiveQueryRequest`].
    pub fn build(self) -> Result<TradeListActiveQueryRequest, BuildError> {
        Ok(TradeListActiveQueryRequest {
            cursor: self.cursor,
            chain: self.chain,
        })
    }
}

