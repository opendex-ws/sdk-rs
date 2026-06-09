pub use crate::prelude::*;

/// Query parameters for trade_list_completed
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TradeListCompletedQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<Address>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<SupportedChainName>,
}

impl TradeListCompletedQueryRequest {
    pub fn builder() -> TradeListCompletedQueryRequestBuilder {
        <TradeListCompletedQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeListCompletedQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
    token: Option<Address>,
    chain: Option<SupportedChainName>,
}

impl TradeListCompletedQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn token(mut self, value: Address) -> Self {
        self.token = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeListCompletedQueryRequest`].
    pub fn build(self) -> Result<TradeListCompletedQueryRequest, BuildError> {
        Ok(TradeListCompletedQueryRequest {
            page: self.page,
            limit: self.limit,
            token: self.token,
            chain: self.chain,
        })
    }
}
