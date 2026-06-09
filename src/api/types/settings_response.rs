pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SettingsResponse {
    #[serde(rename = "createdAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    #[serde(default)]
    pub settings: UserSettings,
    #[serde(rename = "updatedAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub updated_at: DateTime<FixedOffset>,
}

impl SettingsResponse {
    pub fn builder() -> SettingsResponseBuilder {
        <SettingsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SettingsResponseBuilder {
    created_at: Option<DateTime<FixedOffset>>,
    settings: Option<UserSettings>,
    updated_at: Option<DateTime<FixedOffset>>,
}

impl SettingsResponseBuilder {
    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn settings(mut self, value: UserSettings) -> Self {
        self.settings = Some(value);
        self
    }

    pub fn updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SettingsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`created_at`](SettingsResponseBuilder::created_at)
    /// - [`settings`](SettingsResponseBuilder::settings)
    /// - [`updated_at`](SettingsResponseBuilder::updated_at)
    pub fn build(self) -> Result<SettingsResponse, BuildError> {
        Ok(SettingsResponse {
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            settings: self
                .settings
                .ok_or_else(|| BuildError::missing_field("settings"))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
        })
    }
}
