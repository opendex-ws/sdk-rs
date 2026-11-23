pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdateTargetTradeResponseExecution {
    /// Identifies the execution record as an `UPDATE_TARGET` action.
    pub action: UpdateTargetTradeResponseExecutionAction,
    /// Details of the target update, including the target ID and replacement configuration submitted with the request and the resulting live target.
    pub detail: UpdateTargetDetail,
}

impl UpdateTargetTradeResponseExecution {
    pub fn builder() -> UpdateTargetTradeResponseExecutionBuilder {
        <UpdateTargetTradeResponseExecutionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateTargetTradeResponseExecutionBuilder {
    action: Option<UpdateTargetTradeResponseExecutionAction>,
    detail: Option<UpdateTargetDetail>,
}

impl UpdateTargetTradeResponseExecutionBuilder {
    pub fn action(mut self, value: UpdateTargetTradeResponseExecutionAction) -> Self {
        self.action = Some(value);
        self
    }

    pub fn detail(mut self, value: UpdateTargetDetail) -> Self {
        self.detail = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateTargetTradeResponseExecution`].
    /// This method will fail if any of the following fields are not set:
    /// - [`action`](UpdateTargetTradeResponseExecutionBuilder::action)
    /// - [`detail`](UpdateTargetTradeResponseExecutionBuilder::detail)
    pub fn build(self) -> Result<UpdateTargetTradeResponseExecution, BuildError> {
        Ok(UpdateTargetTradeResponseExecution {
            action: self
                .action
                .ok_or_else(|| BuildError::missing_field("action"))?,
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
        })
    }
}
