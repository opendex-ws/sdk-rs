pub use crate::prelude::*;

/// Identifies a live sell target by UUID for removal.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RemoveTargetRequest {
    /// Target to remove. It must be live on the trade for this chain and token, or the request returns 404.
    #[serde(rename = "targetId")]
    pub target_id: String,
}

impl RemoveTargetRequest {
    pub fn builder() -> RemoveTargetRequestBuilder {
        <RemoveTargetRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RemoveTargetRequestBuilder {
    target_id: Option<String>,
}

impl RemoveTargetRequestBuilder {
    pub fn target_id(mut self, value: impl Into<String>) -> Self {
        self.target_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RemoveTargetRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`target_id`](RemoveTargetRequestBuilder::target_id)
    pub fn build(self) -> Result<RemoveTargetRequest, BuildError> {
        Ok(RemoveTargetRequest {
            target_id: self
                .target_id
                .ok_or_else(|| BuildError::missing_field("target_id"))?,
        })
    }
}
