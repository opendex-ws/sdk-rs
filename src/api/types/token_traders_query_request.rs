pub use crate::prelude::*;

/// Query parameters for token_traders
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenTradersQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(rename = "timeRange")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_range: Option<TradersTimeRange>,
}

impl TokenTradersQueryRequest {
    pub fn builder() -> TokenTradersQueryRequestBuilder {
        <TokenTradersQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenTradersQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
    time_range: Option<TradersTimeRange>,
}

impl TokenTradersQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn time_range(mut self, value: TradersTimeRange) -> Self {
        self.time_range = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenTradersQueryRequest`].
    pub fn build(self) -> Result<TokenTradersQueryRequest, BuildError> {
        Ok(TokenTradersQueryRequest {
            page: self.page,
            limit: self.limit,
            time_range: self.time_range,
        })
    }
}
