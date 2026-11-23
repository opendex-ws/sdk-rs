pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UpdateBotStatusRequest {
    /// Status to assign to the bot: `ACTIVE` or `PAUSED`.
    pub status: UpdateBotStatusRequestStatus,
}

impl UpdateBotStatusRequest {
    pub fn builder() -> UpdateBotStatusRequestBuilder {
        <UpdateBotStatusRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateBotStatusRequestBuilder {
    status: Option<UpdateBotStatusRequestStatus>,
}

impl UpdateBotStatusRequestBuilder {
    pub fn status(mut self, value: UpdateBotStatusRequestStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateBotStatusRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](UpdateBotStatusRequestBuilder::status)
    pub fn build(self) -> Result<UpdateBotStatusRequest, BuildError> {
        Ok(UpdateBotStatusRequest {
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
