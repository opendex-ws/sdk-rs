pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateUserSettingsRequest {
    /// The settings to save. Replaces the stored settings.
    pub settings: PublicUserSettings,
}

impl UpdateUserSettingsRequest {
    pub fn builder() -> UpdateUserSettingsRequestBuilder {
        <UpdateUserSettingsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateUserSettingsRequestBuilder {
    settings: Option<PublicUserSettings>,
}

impl UpdateUserSettingsRequestBuilder {
    pub fn settings(mut self, value: PublicUserSettings) -> Self {
        self.settings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateUserSettingsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`settings`](UpdateUserSettingsRequestBuilder::settings)
    pub fn build(self) -> Result<UpdateUserSettingsRequest, BuildError> {
        Ok(UpdateUserSettingsRequest {
            settings: self
                .settings
                .ok_or_else(|| BuildError::missing_field("settings"))?,
        })
    }
}
