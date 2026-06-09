pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TradeConfigsResponse {
    #[serde(default)]
    pub configs: Vec<V2TradeConfigResponse>,
    #[serde(rename = "limitRemaining")]
    #[serde(default)]
    pub limit_remaining: i64,
    #[serde(default)]
    pub total: i64,
}

impl TradeConfigsResponse {
    pub fn builder() -> TradeConfigsResponseBuilder {
        <TradeConfigsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeConfigsResponseBuilder {
    configs: Option<Vec<V2TradeConfigResponse>>,
    limit_remaining: Option<i64>,
    total: Option<i64>,
}

impl TradeConfigsResponseBuilder {
    pub fn configs(mut self, value: Vec<V2TradeConfigResponse>) -> Self {
        self.configs = Some(value);
        self
    }

    pub fn limit_remaining(mut self, value: i64) -> Self {
        self.limit_remaining = Some(value);
        self
    }

    pub fn total(mut self, value: i64) -> Self {
        self.total = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeConfigsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`configs`](TradeConfigsResponseBuilder::configs)
    /// - [`limit_remaining`](TradeConfigsResponseBuilder::limit_remaining)
    /// - [`total`](TradeConfigsResponseBuilder::total)
    pub fn build(self) -> Result<TradeConfigsResponse, BuildError> {
        Ok(TradeConfigsResponse {
            configs: self
                .configs
                .ok_or_else(|| BuildError::missing_field("configs"))?,
            limit_remaining: self
                .limit_remaining
                .ok_or_else(|| BuildError::missing_field("limit_remaining"))?,
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
        })
    }
}
