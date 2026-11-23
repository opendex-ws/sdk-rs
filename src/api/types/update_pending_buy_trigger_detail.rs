pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdatePendingBuyTriggerDetail {
    pub request: UpdatePendingBuyTriggerRequest,
}

impl UpdatePendingBuyTriggerDetail {
    pub fn builder() -> UpdatePendingBuyTriggerDetailBuilder {
        <UpdatePendingBuyTriggerDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdatePendingBuyTriggerDetailBuilder {
    request: Option<UpdatePendingBuyTriggerRequest>,
}

impl UpdatePendingBuyTriggerDetailBuilder {
    pub fn request(mut self, value: UpdatePendingBuyTriggerRequest) -> Self {
        self.request = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdatePendingBuyTriggerDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`request`](UpdatePendingBuyTriggerDetailBuilder::request)
    pub fn build(self) -> Result<UpdatePendingBuyTriggerDetail, BuildError> {
        Ok(UpdatePendingBuyTriggerDetail {
            request: self
                .request
                .ok_or_else(|| BuildError::missing_field("request"))?,
        })
    }
}
