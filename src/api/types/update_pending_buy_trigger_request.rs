pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdatePendingBuyTriggerRequest {
    pub strategy: UpdatePendingBuyTriggerRequestStrategy,
}

impl UpdatePendingBuyTriggerRequest {
    pub fn builder() -> UpdatePendingBuyTriggerRequestBuilder {
        <UpdatePendingBuyTriggerRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdatePendingBuyTriggerRequestBuilder {
    strategy: Option<UpdatePendingBuyTriggerRequestStrategy>,
}

impl UpdatePendingBuyTriggerRequestBuilder {
    pub fn strategy(mut self, value: UpdatePendingBuyTriggerRequestStrategy) -> Self {
        self.strategy = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdatePendingBuyTriggerRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`strategy`](UpdatePendingBuyTriggerRequestBuilder::strategy)
    pub fn build(self) -> Result<UpdatePendingBuyTriggerRequest, BuildError> {
        Ok(UpdatePendingBuyTriggerRequest {
            strategy: self
                .strategy
                .ok_or_else(|| BuildError::missing_field("strategy"))?,
        })
    }
}
