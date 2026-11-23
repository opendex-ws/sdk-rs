pub use crate::prelude::*;

/// Details of a trade-settings update, including the submitted request and any settings changes applied to the trade.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdateSettingsDetail {
    /// Always omitted. Read `trade.settings` for the resulting settings.
    #[serde(rename = "appliedSettings")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub applied_settings: Option<UpdateSettingsDetailAppliedSettings>,
    /// The full `UpdateSettingsRequest` submitted by the client, containing the trade settings to apply.
    pub request: UpdateSettingsRequest,
}

impl UpdateSettingsDetail {
    pub fn builder() -> UpdateSettingsDetailBuilder {
        <UpdateSettingsDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSettingsDetailBuilder {
    applied_settings: Option<UpdateSettingsDetailAppliedSettings>,
    request: Option<UpdateSettingsRequest>,
}

impl UpdateSettingsDetailBuilder {
    pub fn applied_settings(mut self, value: UpdateSettingsDetailAppliedSettings) -> Self {
        self.applied_settings = Some(value);
        self
    }

    pub fn request(mut self, value: UpdateSettingsRequest) -> Self {
        self.request = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateSettingsDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`request`](UpdateSettingsDetailBuilder::request)
    pub fn build(self) -> Result<UpdateSettingsDetail, BuildError> {
        Ok(UpdateSettingsDetail {
            applied_settings: self.applied_settings,
            request: self
                .request
                .ok_or_else(|| BuildError::missing_field("request"))?,
        })
    }
}
