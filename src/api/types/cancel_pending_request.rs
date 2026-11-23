pub use crate::prelude::*;

/// Requests cancellation of one pending or submitted swap, identified by `swapId`. The owning trade is resolved from the swap, so the request stays unambiguous when a token carries several active trades.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct CancelPendingRequest {
    /// The pending or submitted swap to cancel. The owning trade keeps tracking.
    pub swap_id: SwapId,
}

impl CancelPendingRequest {
    pub fn builder() -> CancelPendingRequestBuilder {
        <CancelPendingRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CancelPendingRequestBuilder {
    swap_id: Option<SwapId>,
}

impl CancelPendingRequestBuilder {
    pub fn swap_id(mut self, value: SwapId) -> Self {
        self.swap_id = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CancelPendingRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`swap_id`](CancelPendingRequestBuilder::swap_id)
    pub fn build(self) -> Result<CancelPendingRequest, BuildError> {
        Ok(CancelPendingRequest {
            swap_id: self
                .swap_id
                .ok_or_else(|| BuildError::missing_field("swap_id"))?,
        })
    }
}
