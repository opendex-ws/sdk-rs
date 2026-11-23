pub use crate::prelude::*;

/// Request body for adding a take-profit or stop-loss target to an existing trade.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AddTargetRequest {
    /// Take-profit or stop-loss target to add.
    pub target: TradeTargetConfig,
}

impl AddTargetRequest {
    pub fn builder() -> AddTargetRequestBuilder {
        <AddTargetRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AddTargetRequestBuilder {
    target: Option<TradeTargetConfig>,
}

impl AddTargetRequestBuilder {
    pub fn target(mut self, value: TradeTargetConfig) -> Self {
        self.target = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AddTargetRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`target`](AddTargetRequestBuilder::target)
    pub fn build(self) -> Result<AddTargetRequest, BuildError> {
        Ok(AddTargetRequest {
            target: self
                .target
                .ok_or_else(|| BuildError::missing_field("target"))?,
        })
    }
}
