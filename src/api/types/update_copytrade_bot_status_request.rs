pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateCopytradeBotStatusRequest {
    #[serde(rename = "isActive")]
    #[serde(default)]
    pub is_active: bool,
}

impl UpdateCopytradeBotStatusRequest {
    pub fn builder() -> UpdateCopytradeBotStatusRequestBuilder {
        <UpdateCopytradeBotStatusRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateCopytradeBotStatusRequestBuilder {
    is_active: Option<bool>,
}

impl UpdateCopytradeBotStatusRequestBuilder {
    pub fn is_active(mut self, value: bool) -> Self {
        self.is_active = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateCopytradeBotStatusRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`is_active`](UpdateCopytradeBotStatusRequestBuilder::is_active)
    pub fn build(self) -> Result<UpdateCopytradeBotStatusRequest, BuildError> {
        Ok(UpdateCopytradeBotStatusRequest {
            is_active: self
                .is_active
                .ok_or_else(|| BuildError::missing_field("is_active"))?,
        })
    }
}
