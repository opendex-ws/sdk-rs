pub use crate::prelude::*;

/// Response returned when a pending trade-abort request is accepted. It includes an active-trade snapshot and an execution record for the asynchronous abort.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AbortTradeResponse {
    /// Acknowledges that the abort was accepted, not that it finished. `swapIds` lists the swaps selected for cancellation.
    pub execution: AbortExecution,
    /// The trade as it stood before the abort was processed. Watch later trade updates for the result.
    pub trade: ActiveTrade,
}

impl AbortTradeResponse {
    pub fn builder() -> AbortTradeResponseBuilder {
        <AbortTradeResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AbortTradeResponseBuilder {
    execution: Option<AbortExecution>,
    trade: Option<ActiveTrade>,
}

impl AbortTradeResponseBuilder {
    pub fn execution(mut self, value: AbortExecution) -> Self {
        self.execution = Some(value);
        self
    }

    pub fn trade(mut self, value: ActiveTrade) -> Self {
        self.trade = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AbortTradeResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`execution`](AbortTradeResponseBuilder::execution)
    /// - [`trade`](AbortTradeResponseBuilder::trade)
    pub fn build(self) -> Result<AbortTradeResponse, BuildError> {
        Ok(AbortTradeResponse {
            execution: self
                .execution
                .ok_or_else(|| BuildError::missing_field("execution"))?,
            trade: self
                .trade
                .ok_or_else(|| BuildError::missing_field("trade"))?,
        })
    }
}
