pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MarketplaceViewer {
    #[serde(rename = "botActive")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot_active: Option<bool>,
    #[serde(rename = "botId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot_id: Option<String>,
    /// Unix epoch milliseconds.
    #[serde(rename = "botStartedAtTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot_started_at_timestamp: Option<i64>,
    /// ISO 8601 timestamp string.
    #[serde(rename = "botStartedAtTimestampStr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot_started_at_timestamp_str: Option<String>,
    #[serde(rename = "isOwner")]
    pub is_owner: bool,
    pub saved: bool,
}

impl MarketplaceViewer {
    pub fn builder() -> MarketplaceViewerBuilder {
        <MarketplaceViewerBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketplaceViewerBuilder {
    bot_active: Option<bool>,
    bot_id: Option<String>,
    bot_started_at_timestamp: Option<i64>,
    bot_started_at_timestamp_str: Option<String>,
    is_owner: Option<bool>,
    saved: Option<bool>,
}

impl MarketplaceViewerBuilder {
    pub fn bot_active(mut self, value: bool) -> Self {
        self.bot_active = Some(value);
        self
    }

    pub fn bot_id(mut self, value: impl Into<String>) -> Self {
        self.bot_id = Some(value.into());
        self
    }

    pub fn bot_started_at_timestamp(mut self, value: i64) -> Self {
        self.bot_started_at_timestamp = Some(value);
        self
    }

    pub fn bot_started_at_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.bot_started_at_timestamp_str = Some(value.into());
        self
    }

    pub fn is_owner(mut self, value: bool) -> Self {
        self.is_owner = Some(value);
        self
    }

    pub fn saved(mut self, value: bool) -> Self {
        self.saved = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketplaceViewer`].
    /// This method will fail if any of the following fields are not set:
    /// - [`is_owner`](MarketplaceViewerBuilder::is_owner)
    /// - [`saved`](MarketplaceViewerBuilder::saved)
    pub fn build(self) -> Result<MarketplaceViewer, BuildError> {
        Ok(MarketplaceViewer {
            bot_active: self.bot_active,
            bot_id: self.bot_id,
            bot_started_at_timestamp: self.bot_started_at_timestamp,
            bot_started_at_timestamp_str: self.bot_started_at_timestamp_str,
            is_owner: self
                .is_owner
                .ok_or_else(|| BuildError::missing_field("is_owner"))?,
            saved: self
                .saved
                .ok_or_else(|| BuildError::missing_field("saved"))?,
        })
    }
}
