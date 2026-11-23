pub use crate::prelude::*;

/// Response returned after a target is added to an active trade. It includes the refreshed trade and execution details for the `ADD_TARGET` action.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AddTargetTradeResponse {
    pub execution: AddTargetTradeResponseExecution,
    /// The trade after the target was added.
    pub trade: ActiveTrade,
}

impl AddTargetTradeResponse {
    pub fn builder() -> AddTargetTradeResponseBuilder {
        <AddTargetTradeResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AddTargetTradeResponseBuilder {
    execution: Option<AddTargetTradeResponseExecution>,
    trade: Option<ActiveTrade>,
}

impl AddTargetTradeResponseBuilder {
    pub fn execution(mut self, value: AddTargetTradeResponseExecution) -> Self {
        self.execution = Some(value);
        self
    }

    pub fn trade(mut self, value: ActiveTrade) -> Self {
        self.trade = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AddTargetTradeResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`execution`](AddTargetTradeResponseBuilder::execution)
    /// - [`trade`](AddTargetTradeResponseBuilder::trade)
    pub fn build(self) -> Result<AddTargetTradeResponse, BuildError> {
        Ok(AddTargetTradeResponse {
            execution: self
                .execution
                .ok_or_else(|| BuildError::missing_field("execution"))?,
            trade: self
                .trade
                .ok_or_else(|| BuildError::missing_field("trade"))?,
        })
    }
}
