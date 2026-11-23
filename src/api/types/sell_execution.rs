pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SellExecution {
    /// Identifies this execution as a sell operation; the value is always `SELL`.
    pub action: SellExecutionAction,
    /// The sell request details associated with this execution.
    pub detail: SellExecutionDetail,
    /// Identifiers of the swaps included in this sell execution.
    #[serde(rename = "swapIds")]
    pub swap_ids: Vec<SwapId>,
}

impl SellExecution {
    pub fn builder() -> SellExecutionBuilder {
        <SellExecutionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SellExecutionBuilder {
    action: Option<SellExecutionAction>,
    detail: Option<SellExecutionDetail>,
    swap_ids: Option<Vec<SwapId>>,
}

impl SellExecutionBuilder {
    pub fn action(mut self, value: SellExecutionAction) -> Self {
        self.action = Some(value);
        self
    }

    pub fn detail(mut self, value: SellExecutionDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn swap_ids(mut self, value: Vec<SwapId>) -> Self {
        self.swap_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SellExecution`].
    /// This method will fail if any of the following fields are not set:
    /// - [`action`](SellExecutionBuilder::action)
    /// - [`detail`](SellExecutionBuilder::detail)
    /// - [`swap_ids`](SellExecutionBuilder::swap_ids)
    pub fn build(self) -> Result<SellExecution, BuildError> {
        Ok(SellExecution {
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
