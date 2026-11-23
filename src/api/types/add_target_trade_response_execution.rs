pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AddTargetTradeResponseExecution {
    /// Identifies the executed action; this response always returns `ADD_TARGET`.
    pub action: AddTargetTradeResponseExecutionAction,
    /// Details of the target added by the action, including the processed request, resulting target, and applied settings.
    pub detail: AddTargetDetail,
}

impl AddTargetTradeResponseExecution {
    pub fn builder() -> AddTargetTradeResponseExecutionBuilder {
        <AddTargetTradeResponseExecutionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AddTargetTradeResponseExecutionBuilder {
    action: Option<AddTargetTradeResponseExecutionAction>,
    detail: Option<AddTargetDetail>,
}

impl AddTargetTradeResponseExecutionBuilder {
    pub fn action(mut self, value: AddTargetTradeResponseExecutionAction) -> Self {
        self.action = Some(value);
        self
    }

    pub fn detail(mut self, value: AddTargetDetail) -> Self {
        self.detail = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AddTargetTradeResponseExecution`].
    /// This method will fail if any of the following fields are not set:
    /// - [`action`](AddTargetTradeResponseExecutionBuilder::action)
    /// - [`detail`](AddTargetTradeResponseExecutionBuilder::detail)
    pub fn build(self) -> Result<AddTargetTradeResponseExecution, BuildError> {
        Ok(AddTargetTradeResponseExecution {
            action: self
                .action
                .ok_or_else(|| BuildError::missing_field("action"))?,
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
        })
    }
}
