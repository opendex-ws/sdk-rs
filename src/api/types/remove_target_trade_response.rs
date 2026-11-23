pub use crate::prelude::*;

/// Response to a request to remove a trade target. It includes the operation result and the active trade state after the request.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RemoveTargetTradeResponse {
    pub execution: RemoveTargetTradeResponseExecution,
    /// The active trade after the target-removal operation.
    pub trade: ActiveTrade,
}

impl RemoveTargetTradeResponse {
    pub fn builder() -> RemoveTargetTradeResponseBuilder {
        <RemoveTargetTradeResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RemoveTargetTradeResponseBuilder {
    execution: Option<RemoveTargetTradeResponseExecution>,
    trade: Option<ActiveTrade>,
}

impl RemoveTargetTradeResponseBuilder {
    pub fn execution(mut self, value: RemoveTargetTradeResponseExecution) -> Self {
        self.execution = Some(value);
        self
    }

    pub fn trade(mut self, value: ActiveTrade) -> Self {
        self.trade = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RemoveTargetTradeResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`execution`](RemoveTargetTradeResponseBuilder::execution)
    /// - [`trade`](RemoveTargetTradeResponseBuilder::trade)
    pub fn build(self) -> Result<RemoveTargetTradeResponse, BuildError> {
        Ok(RemoveTargetTradeResponse {
            execution: self
                .execution
                .ok_or_else(|| BuildError::missing_field("execution"))?,
            trade: self
                .trade
                .ok_or_else(|| BuildError::missing_field("trade"))?,
        })
    }
}
