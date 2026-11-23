pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BuyExecution {
    /// The action represented by this execution result. Always `BUY`.
    pub action: BuyExecutionAction,
    /// Request details and settings applied to this BUY execution.
    pub detail: BuyExecutionDetail,
    /// Identifiers of the swap record created for this BUY execution. The array contains the accepted buy's swap ID; the swap may still be pending when the response is returned because submission is asynchronous.
    #[serde(rename = "swapIds")]
    pub swap_ids: Vec<SwapId>,
}

impl BuyExecution {
    pub fn builder() -> BuyExecutionBuilder {
        <BuyExecutionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BuyExecutionBuilder {
    action: Option<BuyExecutionAction>,
    detail: Option<BuyExecutionDetail>,
    swap_ids: Option<Vec<SwapId>>,
}

impl BuyExecutionBuilder {
    pub fn action(mut self, value: BuyExecutionAction) -> Self {
        self.action = Some(value);
        self
    }

    pub fn detail(mut self, value: BuyExecutionDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn swap_ids(mut self, value: Vec<SwapId>) -> Self {
        self.swap_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BuyExecution`].
    /// This method will fail if any of the following fields are not set:
    /// - [`action`](BuyExecutionBuilder::action)
    /// - [`detail`](BuyExecutionBuilder::detail)
    /// - [`swap_ids`](BuyExecutionBuilder::swap_ids)
    pub fn build(self) -> Result<BuyExecution, BuildError> {
        Ok(BuyExecution {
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
