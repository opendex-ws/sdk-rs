pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateAutobuyBotStatusRequest {
    #[serde(rename = "isActive")]
    #[serde(default)]
    pub is_active: bool,
}

impl UpdateAutobuyBotStatusRequest {
    pub fn builder() -> UpdateAutobuyBotStatusRequestBuilder {
        <UpdateAutobuyBotStatusRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateAutobuyBotStatusRequestBuilder {
    is_active: Option<bool>,
}

impl UpdateAutobuyBotStatusRequestBuilder {
    pub fn is_active(mut self, value: bool) -> Self {
        self.is_active = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateAutobuyBotStatusRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`is_active`](UpdateAutobuyBotStatusRequestBuilder::is_active)
    pub fn build(self) -> Result<UpdateAutobuyBotStatusRequest, BuildError> {
        Ok(UpdateAutobuyBotStatusRequest {
            is_active: self
                .is_active
                .ok_or_else(|| BuildError::missing_field("is_active"))?,
        })
    }
}
