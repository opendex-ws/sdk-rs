pub use crate::prelude::*;

/// Response containing the active trade and execution details for a sell operation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SellTradeResponse {
    /// Details of the sell execution, including the associated request and swap identifiers.
    pub execution: SellExecution,
    /// The active trade associated with the sell operation.
    pub trade: ActiveTrade,
}

impl SellTradeResponse {
    pub fn builder() -> SellTradeResponseBuilder {
        <SellTradeResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SellTradeResponseBuilder {
    execution: Option<SellExecution>,
    trade: Option<ActiveTrade>,
}

impl SellTradeResponseBuilder {
    pub fn execution(mut self, value: SellExecution) -> Self {
        self.execution = Some(value);
        self
    }

    pub fn trade(mut self, value: ActiveTrade) -> Self {
        self.trade = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SellTradeResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`execution`](SellTradeResponseBuilder::execution)
    /// - [`trade`](SellTradeResponseBuilder::trade)
    pub fn build(self) -> Result<SellTradeResponse, BuildError> {
        Ok(SellTradeResponse {
            execution: self
                .execution
                .ok_or_else(|| BuildError::missing_field("execution"))?,
            trade: self
                .trade
                .ok_or_else(|| BuildError::missing_field("trade"))?,
        })
    }
}
