pub use crate::prelude::*;

/// Response returned when a buy is accepted, containing the refreshed active trade and buy execution details.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BuyTradeResponse {
    /// What the buy did, including the swap identifiers it created.
    pub execution: BuyExecution,
    /// The trade after the buy request, including its status, settings, targets, pending swaps, and current valuation.
    pub trade: ActiveTrade,
}

impl BuyTradeResponse {
    pub fn builder() -> BuyTradeResponseBuilder {
        <BuyTradeResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BuyTradeResponseBuilder {
    execution: Option<BuyExecution>,
    trade: Option<ActiveTrade>,
}

impl BuyTradeResponseBuilder {
    pub fn execution(mut self, value: BuyExecution) -> Self {
        self.execution = Some(value);
        self
    }

    pub fn trade(mut self, value: ActiveTrade) -> Self {
        self.trade = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BuyTradeResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`execution`](BuyTradeResponseBuilder::execution)
    /// - [`trade`](BuyTradeResponseBuilder::trade)
    pub fn build(self) -> Result<BuyTradeResponse, BuildError> {
        Ok(BuyTradeResponse {
            execution: self
                .execution
                .ok_or_else(|| BuildError::missing_field("execution"))?,
            trade: self
                .trade
                .ok_or_else(|| BuildError::missing_field("trade"))?,
        })
    }
}
