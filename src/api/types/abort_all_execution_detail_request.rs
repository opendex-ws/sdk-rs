pub use crate::prelude::*;

/// Echo of the accepted cancel body, identifying the targeted trade.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AbortAllExecutionDetailRequest {
    #[serde(rename = "tradeId")]
    pub trade_id: TradeId,
}

impl AbortAllExecutionDetailRequest {
    pub fn builder() -> AbortAllExecutionDetailRequestBuilder {
        <AbortAllExecutionDetailRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AbortAllExecutionDetailRequestBuilder {
    trade_id: Option<TradeId>,
}

impl AbortAllExecutionDetailRequestBuilder {
    pub fn trade_id(mut self, value: TradeId) -> Self {
        self.trade_id = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AbortAllExecutionDetailRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_id`](AbortAllExecutionDetailRequestBuilder::trade_id)
    pub fn build(self) -> Result<AbortAllExecutionDetailRequest, BuildError> {
        Ok(AbortAllExecutionDetailRequest {
            trade_id: self
                .trade_id
                .ok_or_else(|| BuildError::missing_field("trade_id"))?,
        })
    }
}
