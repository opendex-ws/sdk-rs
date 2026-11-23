pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RemoveTargetTradeResponseExecution {
    /// Identifies the operation as target removal; always `REMOVE_TARGET` in this response.
    pub action: RemoveTargetTradeResponseExecutionAction,
    /// Details of the target-removal request, including its request identifier and any settings applied to the trade.
    pub detail: RemoveTargetDetail,
}

impl RemoveTargetTradeResponseExecution {
    pub fn builder() -> RemoveTargetTradeResponseExecutionBuilder {
        <RemoveTargetTradeResponseExecutionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RemoveTargetTradeResponseExecutionBuilder {
    action: Option<RemoveTargetTradeResponseExecutionAction>,
    detail: Option<RemoveTargetDetail>,
}

impl RemoveTargetTradeResponseExecutionBuilder {
    pub fn action(mut self, value: RemoveTargetTradeResponseExecutionAction) -> Self {
        self.action = Some(value);
        self
    }

    pub fn detail(mut self, value: RemoveTargetDetail) -> Self {
        self.detail = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RemoveTargetTradeResponseExecution`].
    /// This method will fail if any of the following fields are not set:
    /// - [`action`](RemoveTargetTradeResponseExecutionBuilder::action)
    /// - [`detail`](RemoveTargetTradeResponseExecutionBuilder::detail)
    pub fn build(self) -> Result<RemoveTargetTradeResponseExecution, BuildError> {
        Ok(RemoveTargetTradeResponseExecution {
            action: self
                .action
                .ok_or_else(|| BuildError::missing_field("action"))?,
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
        })
    }
}
