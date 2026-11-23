pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdateSettingsTradeResponseExecution {
    /// Identifies this record as a trade-settings replacement. Its value is always UPDATE_SETTINGS.
    pub action: UpdateSettingsTradeResponseExecutionAction,
    /// Details the settings replacement and includes the submitted settings request. `appliedSettings` is omitted in this response.
    pub detail: UpdateSettingsDetail,
}

impl UpdateSettingsTradeResponseExecution {
    pub fn builder() -> UpdateSettingsTradeResponseExecutionBuilder {
        <UpdateSettingsTradeResponseExecutionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSettingsTradeResponseExecutionBuilder {
    action: Option<UpdateSettingsTradeResponseExecutionAction>,
    detail: Option<UpdateSettingsDetail>,
}

impl UpdateSettingsTradeResponseExecutionBuilder {
    pub fn action(mut self, value: UpdateSettingsTradeResponseExecutionAction) -> Self {
        self.action = Some(value);
        self
    }

    pub fn detail(mut self, value: UpdateSettingsDetail) -> Self {
        self.detail = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateSettingsTradeResponseExecution`].
    /// This method will fail if any of the following fields are not set:
    /// - [`action`](UpdateSettingsTradeResponseExecutionBuilder::action)
    /// - [`detail`](UpdateSettingsTradeResponseExecutionBuilder::detail)
    pub fn build(self) -> Result<UpdateSettingsTradeResponseExecution, BuildError> {
        Ok(UpdateSettingsTradeResponseExecution {
            action: self
                .action
                .ok_or_else(|| BuildError::missing_field("action"))?,
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
        })
    }
}
