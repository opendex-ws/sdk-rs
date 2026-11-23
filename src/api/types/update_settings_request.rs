pub use crate::prelude::*;

/// Request payload containing the complete settings configuration for updating an existing active trade.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdateSettingsRequest {
    /// Complete replacement settings for the trade. The buy trigger and any pending conditional buy are left alone.
    pub settings: TradeSettings,
}

impl UpdateSettingsRequest {
    pub fn builder() -> UpdateSettingsRequestBuilder {
        <UpdateSettingsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSettingsRequestBuilder {
    settings: Option<TradeSettings>,
}

impl UpdateSettingsRequestBuilder {
    pub fn settings(mut self, value: TradeSettings) -> Self {
        self.settings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateSettingsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`settings`](UpdateSettingsRequestBuilder::settings)
    pub fn build(self) -> Result<UpdateSettingsRequest, BuildError> {
        Ok(UpdateSettingsRequest {
            settings: self
                .settings
                .ok_or_else(|| BuildError::missing_field("settings"))?,
        })
    }
}
