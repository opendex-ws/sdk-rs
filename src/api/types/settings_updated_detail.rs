pub use crate::prelude::*;

/// Details for a successfully processed settings update. It identifies the `UPDATE_SETTINGS` action, echoes the submitted request, and reports any settings changes in `appliedSettings`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SettingsUpdatedDetail {
    /// Identifies the settings-update operation.
    pub action: SettingsUpdatedDetailAction,
    /// Always an empty object. Read `trade.settings` for the resulting settings.
    #[serde(rename = "appliedSettings")]
    pub applied_settings: SettingsUpdatedDetailAppliedSettings,
    /// The complete `UpdateSettingsRequest` submitted for this settings update, including the requested `TradeSettings` values.
    pub request: UpdateSettingsRequest,
}

impl SettingsUpdatedDetail {
    pub fn builder() -> SettingsUpdatedDetailBuilder {
        <SettingsUpdatedDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SettingsUpdatedDetailBuilder {
    action: Option<SettingsUpdatedDetailAction>,
    applied_settings: Option<SettingsUpdatedDetailAppliedSettings>,
    request: Option<UpdateSettingsRequest>,
}

impl SettingsUpdatedDetailBuilder {
    pub fn action(mut self, value: SettingsUpdatedDetailAction) -> Self {
        self.action = Some(value);
        self
    }

    pub fn applied_settings(mut self, value: SettingsUpdatedDetailAppliedSettings) -> Self {
        self.applied_settings = Some(value);
        self
    }

    pub fn request(mut self, value: UpdateSettingsRequest) -> Self {
        self.request = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SettingsUpdatedDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`action`](SettingsUpdatedDetailBuilder::action)
    /// - [`applied_settings`](SettingsUpdatedDetailBuilder::applied_settings)
    /// - [`request`](SettingsUpdatedDetailBuilder::request)
    pub fn build(self) -> Result<SettingsUpdatedDetail, BuildError> {
        Ok(SettingsUpdatedDetail {
            action: self
                .action
                .ok_or_else(|| BuildError::missing_field("action"))?,
            applied_settings: self
                .applied_settings
                .ok_or_else(|| BuildError::missing_field("applied_settings"))?,
            request: self
                .request
                .ok_or_else(|| BuildError::missing_field("request"))?,
        })
    }
}
