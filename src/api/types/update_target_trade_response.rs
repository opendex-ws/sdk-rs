pub use crate::prelude::*;

/// Successful response after updating a sell target. `trade` contains the refreshed active-trade state, and `execution` records the `UPDATE_TARGET` action and its details.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdateTargetTradeResponse {
    pub execution: UpdateTargetTradeResponseExecution,
    /// Refreshed active-trade state after the sell-target update.
    pub trade: ActiveTrade,
}

impl UpdateTargetTradeResponse {
    pub fn builder() -> UpdateTargetTradeResponseBuilder {
        <UpdateTargetTradeResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateTargetTradeResponseBuilder {
    execution: Option<UpdateTargetTradeResponseExecution>,
    trade: Option<ActiveTrade>,
}

impl UpdateTargetTradeResponseBuilder {
    pub fn execution(mut self, value: UpdateTargetTradeResponseExecution) -> Self {
        self.execution = Some(value);
        self
    }

    pub fn trade(mut self, value: ActiveTrade) -> Self {
        self.trade = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateTargetTradeResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`execution`](UpdateTargetTradeResponseBuilder::execution)
    /// - [`trade`](UpdateTargetTradeResponseBuilder::trade)
    pub fn build(self) -> Result<UpdateTargetTradeResponse, BuildError> {
        Ok(UpdateTargetTradeResponse {
            execution: self
                .execution
                .ok_or_else(|| BuildError::missing_field("execution"))?,
            trade: self
                .trade
                .ok_or_else(|| BuildError::missing_field("trade"))?,
        })
    }
}
