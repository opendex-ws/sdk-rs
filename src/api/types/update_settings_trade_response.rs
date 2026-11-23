pub use crate::prelude::*;

/// Result of replacing an active trade’s TradeSettings fields while preserving its position-level buy trigger and pending conditional buys. It includes the refreshed active trade and an execution record with the submitted settings.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdateSettingsTradeResponse {
    pub execution: UpdateSettingsTradeResponseExecution,
    /// The trade after the settings were replaced.
    pub trade: ActiveTrade,
}

impl UpdateSettingsTradeResponse {
    pub fn builder() -> UpdateSettingsTradeResponseBuilder {
        <UpdateSettingsTradeResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSettingsTradeResponseBuilder {
    execution: Option<UpdateSettingsTradeResponseExecution>,
    trade: Option<ActiveTrade>,
}

impl UpdateSettingsTradeResponseBuilder {
    pub fn execution(mut self, value: UpdateSettingsTradeResponseExecution) -> Self {
        self.execution = Some(value);
        self
    }

    pub fn trade(mut self, value: ActiveTrade) -> Self {
        self.trade = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateSettingsTradeResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`execution`](UpdateSettingsTradeResponseBuilder::execution)
    /// - [`trade`](UpdateSettingsTradeResponseBuilder::trade)
    pub fn build(self) -> Result<UpdateSettingsTradeResponse, BuildError> {
        Ok(UpdateSettingsTradeResponse {
            execution: self
                .execution
                .ok_or_else(|| BuildError::missing_field("execution"))?,
            trade: self
                .trade
                .ok_or_else(|| BuildError::missing_field("trade"))?,
        })
    }
}
