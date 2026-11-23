pub use crate::prelude::*;

/// Request to completely replace the configuration of an existing live trade target. `targetId` identifies the target, and `target` supplies its replacement configuration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdateTargetRequest {
    /// Replacement configuration for the target. It replaces the whole target rather than patching it.
    pub target: TradeTargetConfig,
    /// Target to replace. It must be live on the trade for this chain and token, or the request returns 404.
    #[serde(rename = "targetId")]
    pub target_id: String,
}

impl UpdateTargetRequest {
    pub fn builder() -> UpdateTargetRequestBuilder {
        <UpdateTargetRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateTargetRequestBuilder {
    target: Option<TradeTargetConfig>,
    target_id: Option<String>,
}

impl UpdateTargetRequestBuilder {
    pub fn target(mut self, value: TradeTargetConfig) -> Self {
        self.target = Some(value);
        self
    }

    pub fn target_id(mut self, value: impl Into<String>) -> Self {
        self.target_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateTargetRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`target`](UpdateTargetRequestBuilder::target)
    /// - [`target_id`](UpdateTargetRequestBuilder::target_id)
    pub fn build(self) -> Result<UpdateTargetRequest, BuildError> {
        Ok(UpdateTargetRequest {
            target: self
                .target
                .ok_or_else(|| BuildError::missing_field("target"))?,
            target_id: self
                .target_id
                .ok_or_else(|| BuildError::missing_field("target_id"))?,
        })
    }
}
