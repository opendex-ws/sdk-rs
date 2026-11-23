pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdatePendingBuyTriggerTradeResponseExecution {
    pub action: UpdatePendingBuyTriggerTradeResponseExecutionAction,
    pub detail: UpdatePendingBuyTriggerDetail,
    #[serde(rename = "swapIds")]
    pub swap_ids: Vec<SwapId>,
}

impl UpdatePendingBuyTriggerTradeResponseExecution {
    pub fn builder() -> UpdatePendingBuyTriggerTradeResponseExecutionBuilder {
        <UpdatePendingBuyTriggerTradeResponseExecutionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdatePendingBuyTriggerTradeResponseExecutionBuilder {
    action: Option<UpdatePendingBuyTriggerTradeResponseExecutionAction>,
    detail: Option<UpdatePendingBuyTriggerDetail>,
    swap_ids: Option<Vec<SwapId>>,
}

impl UpdatePendingBuyTriggerTradeResponseExecutionBuilder {
    pub fn action(mut self, value: UpdatePendingBuyTriggerTradeResponseExecutionAction) -> Self {
        self.action = Some(value);
        self
    }

    pub fn detail(mut self, value: UpdatePendingBuyTriggerDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn swap_ids(mut self, value: Vec<SwapId>) -> Self {
        self.swap_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdatePendingBuyTriggerTradeResponseExecution`].
    /// This method will fail if any of the following fields are not set:
    /// - [`action`](UpdatePendingBuyTriggerTradeResponseExecutionBuilder::action)
    /// - [`detail`](UpdatePendingBuyTriggerTradeResponseExecutionBuilder::detail)
    /// - [`swap_ids`](UpdatePendingBuyTriggerTradeResponseExecutionBuilder::swap_ids)
    pub fn build(self) -> Result<UpdatePendingBuyTriggerTradeResponseExecution, BuildError> {
        Ok(UpdatePendingBuyTriggerTradeResponseExecution {
            action: self
                .action
                .ok_or_else(|| BuildError::missing_field("action"))?,
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            swap_ids: self
                .swap_ids
                .ok_or_else(|| BuildError::missing_field("swap_ids"))?,
        })
    }
}
