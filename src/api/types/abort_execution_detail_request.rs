pub use crate::prelude::*;

/// Echo of the accepted cancellation request. It does not confirm that cancellation finished.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AbortExecutionDetailRequest {
    /// Integer identifier of the cancellable pending or submitted swap targeted by the request. An identifier that is not cancellable for the trade is rejected.
    #[serde(rename = "swapId")]
    pub swap_id: SwapId,
}

impl AbortExecutionDetailRequest {
    pub fn builder() -> AbortExecutionDetailRequestBuilder {
        <AbortExecutionDetailRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AbortExecutionDetailRequestBuilder {
    swap_id: Option<SwapId>,
}

impl AbortExecutionDetailRequestBuilder {
    pub fn swap_id(mut self, value: SwapId) -> Self {
        self.swap_id = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AbortExecutionDetailRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`swap_id`](AbortExecutionDetailRequestBuilder::swap_id)
    pub fn build(self) -> Result<AbortExecutionDetailRequest, BuildError> {
        Ok(AbortExecutionDetailRequest {
            swap_id: self
                .swap_id
                .ok_or_else(|| BuildError::missing_field("swap_id"))?,
        })
    }
}
