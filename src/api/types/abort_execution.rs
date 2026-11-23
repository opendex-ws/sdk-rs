pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AbortExecution {
    /// Action discriminator for an abort request. This value is always `ABORT`.
    pub action: AbortExecutionAction,
    /// Details accompanying the abort request. See `AbortExecutionDetail` for the accepted structure and values.
    pub detail: AbortExecutionDetail,
    /// Swap IDs selected for the accepted `ABORT` action. For a cancel-by-swap request this contains the requested `swapId`. The IDs describe the requested scope, not completed aborts; completion or failure is reported asynchronously.
    #[serde(rename = "swapIds")]
    pub swap_ids: Vec<SwapId>,
}

impl AbortExecution {
    pub fn builder() -> AbortExecutionBuilder {
        <AbortExecutionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AbortExecutionBuilder {
    action: Option<AbortExecutionAction>,
    detail: Option<AbortExecutionDetail>,
    swap_ids: Option<Vec<SwapId>>,
}

impl AbortExecutionBuilder {
    pub fn action(mut self, value: AbortExecutionAction) -> Self {
        self.action = Some(value);
        self
    }

    pub fn detail(mut self, value: AbortExecutionDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn swap_ids(mut self, value: Vec<SwapId>) -> Self {
        self.swap_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AbortExecution`].
    /// This method will fail if any of the following fields are not set:
    /// - [`action`](AbortExecutionBuilder::action)
    /// - [`detail`](AbortExecutionBuilder::detail)
    /// - [`swap_ids`](AbortExecutionBuilder::swap_ids)
    pub fn build(self) -> Result<AbortExecution, BuildError> {
        Ok(AbortExecution {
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
