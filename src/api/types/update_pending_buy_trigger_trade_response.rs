pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdatePendingBuyTriggerTradeResponse {
    pub execution: UpdatePendingBuyTriggerTradeResponseExecution,
    pub trade: ActiveTrade,
}

impl UpdatePendingBuyTriggerTradeResponse {
    pub fn builder() -> UpdatePendingBuyTriggerTradeResponseBuilder {
        <UpdatePendingBuyTriggerTradeResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdatePendingBuyTriggerTradeResponseBuilder {
    execution: Option<UpdatePendingBuyTriggerTradeResponseExecution>,
    trade: Option<ActiveTrade>,
}

impl UpdatePendingBuyTriggerTradeResponseBuilder {
    pub fn execution(mut self, value: UpdatePendingBuyTriggerTradeResponseExecution) -> Self {
        self.execution = Some(value);
        self
    }

    pub fn trade(mut self, value: ActiveTrade) -> Self {
        self.trade = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdatePendingBuyTriggerTradeResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`execution`](UpdatePendingBuyTriggerTradeResponseBuilder::execution)
    /// - [`trade`](UpdatePendingBuyTriggerTradeResponseBuilder::trade)
    pub fn build(self) -> Result<UpdatePendingBuyTriggerTradeResponse, BuildError> {
        Ok(UpdatePendingBuyTriggerTradeResponse {
            execution: self
                .execution
                .ok_or_else(|| BuildError::missing_field("execution"))?,
            trade: self
                .trade
                .ok_or_else(|| BuildError::missing_field("trade"))?,
        })
    }
}
