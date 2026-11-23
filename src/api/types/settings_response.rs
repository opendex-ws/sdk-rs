pub use crate::prelude::*;

/// The user's public settings with creation and most recent update timestamps and their ages at response generation.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SettingsResponse {
    /// Seconds elapsed since `createdAtTimestamp` when the response was built.
    #[serde(rename = "createdAtAgeSeconds")]
    pub created_at_age_seconds: i64,
    /// Creation time as Unix epoch milliseconds.
    #[serde(rename = "createdAtTimestamp")]
    pub created_at_timestamp: i64,
    /// ISO 8601 string for `createdAtTimestamp`.
    #[serde(rename = "createdAtTimestampStr")]
    pub created_at_timestamp_str: String,
    /// The user's public settings.
    pub settings: PublicUserSettings,
    /// Seconds elapsed since `updatedAtTimestamp` when the response was built.
    #[serde(rename = "updatedAtAgeSeconds")]
    pub updated_at_age_seconds: i64,
    /// Last update time as Unix epoch milliseconds.
    #[serde(rename = "updatedAtTimestamp")]
    pub updated_at_timestamp: i64,
    /// ISO 8601 string for `updatedAtTimestamp`.
    #[serde(rename = "updatedAtTimestampStr")]
    pub updated_at_timestamp_str: String,
}

impl SettingsResponse {
    pub fn builder() -> SettingsResponseBuilder {
        <SettingsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SettingsResponseBuilder {
    created_at_age_seconds: Option<i64>,
    created_at_timestamp: Option<i64>,
    created_at_timestamp_str: Option<String>,
    settings: Option<PublicUserSettings>,
    updated_at_age_seconds: Option<i64>,
    updated_at_timestamp: Option<i64>,
    updated_at_timestamp_str: Option<String>,
}

impl SettingsResponseBuilder {
    pub fn created_at_age_seconds(mut self, value: i64) -> Self {
        self.created_at_age_seconds = Some(value);
        self
    }

    pub fn created_at_timestamp(mut self, value: i64) -> Self {
        self.created_at_timestamp = Some(value);
        self
    }

    pub fn created_at_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.created_at_timestamp_str = Some(value.into());
        self
    }

    pub fn settings(mut self, value: PublicUserSettings) -> Self {
        self.settings = Some(value);
        self
    }

    pub fn updated_at_age_seconds(mut self, value: i64) -> Self {
        self.updated_at_age_seconds = Some(value);
        self
    }

    pub fn updated_at_timestamp(mut self, value: i64) -> Self {
        self.updated_at_timestamp = Some(value);
        self
    }

    pub fn updated_at_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.updated_at_timestamp_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SettingsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`created_at_age_seconds`](SettingsResponseBuilder::created_at_age_seconds)
    /// - [`created_at_timestamp`](SettingsResponseBuilder::created_at_timestamp)
    /// - [`created_at_timestamp_str`](SettingsResponseBuilder::created_at_timestamp_str)
    /// - [`settings`](SettingsResponseBuilder::settings)
    /// - [`updated_at_age_seconds`](SettingsResponseBuilder::updated_at_age_seconds)
    /// - [`updated_at_timestamp`](SettingsResponseBuilder::updated_at_timestamp)
    /// - [`updated_at_timestamp_str`](SettingsResponseBuilder::updated_at_timestamp_str)
    pub fn build(self) -> Result<SettingsResponse, BuildError> {
        Ok(SettingsResponse {
            created_at_age_seconds: self
                .created_at_age_seconds
                .ok_or_else(|| BuildError::missing_field("created_at_age_seconds"))?,
            created_at_timestamp: self
                .created_at_timestamp
                .ok_or_else(|| BuildError::missing_field("created_at_timestamp"))?,
            created_at_timestamp_str: self
                .created_at_timestamp_str
                .ok_or_else(|| BuildError::missing_field("created_at_timestamp_str"))?,
            settings: self
                .settings
                .ok_or_else(|| BuildError::missing_field("settings"))?,
            updated_at_age_seconds: self
                .updated_at_age_seconds
                .ok_or_else(|| BuildError::missing_field("updated_at_age_seconds"))?,
            updated_at_timestamp: self
                .updated_at_timestamp
                .ok_or_else(|| BuildError::missing_field("updated_at_timestamp"))?,
            updated_at_timestamp_str: self
                .updated_at_timestamp_str
                .ok_or_else(|| BuildError::missing_field("updated_at_timestamp_str"))?,
        })
    }
}
