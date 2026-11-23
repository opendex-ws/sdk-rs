pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AbortAllExecution {
    /// Action discriminator for aborting all applicable swaps; always `ABORT_ALL`.
    pub action: AbortAllExecutionAction,
    /// Details of the cancel-by-trade request. The `request` member echoes the submitted `tradeId`.
    pub detail: AbortAllExecutionDetail,
    /// IDs of the pending or submitted swaps selected for the abort-all operation in the matched active trade. This server-selected array may be empty when no such swaps are available; it is not a caller-supplied filter.
    #[serde(rename = "swapIds")]
    pub swap_ids: Vec<SwapId>,
}

impl AbortAllExecution {
    pub fn builder() -> AbortAllExecutionBuilder {
        <AbortAllExecutionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AbortAllExecutionBuilder {
    action: Option<AbortAllExecutionAction>,
    detail: Option<AbortAllExecutionDetail>,
    swap_ids: Option<Vec<SwapId>>,
}

impl AbortAllExecutionBuilder {
    pub fn action(mut self, value: AbortAllExecutionAction) -> Self {
        self.action = Some(value);
        self
    }

    pub fn detail(mut self, value: AbortAllExecutionDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn swap_ids(mut self, value: Vec<SwapId>) -> Self {
        self.swap_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AbortAllExecution`].
    /// This method will fail if any of the following fields are not set:
    /// - [`action`](AbortAllExecutionBuilder::action)
    /// - [`detail`](AbortAllExecutionBuilder::detail)
    /// - [`swap_ids`](AbortAllExecutionBuilder::swap_ids)
    pub fn build(self) -> Result<AbortAllExecution, BuildError> {
        Ok(AbortAllExecution {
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
