pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WatchlistSourceItemSourceDetails {
    pub automation: TradeAutomation,
    /// String form of the saved list's UUID. Use it to identify or select this `LIST` source.
    pub id: String,
    /// Configured human-readable name of the saved list.
    pub name: String,
    /// Photo identifier for the list source avatar, or `null` when no photo is configured.
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
    /// Details for a LIST source, including its required `tokenFilter` configuration and an optional read-only enriched view of configured source identities. The sources view is omitted when no configured identities resolve and excludes identities that cannot be resolved.
    #[serde(rename = "sourceDetails")]
    pub source_details: WatchlistSourceItemSourceDetailsSourceDetails,
    /// Identifies this watchlist source as a list source. The value is always `LIST`.
    pub r#type: WatchlistSourceItemSourceDetailsType,
}

impl WatchlistSourceItemSourceDetails {
    pub fn builder() -> WatchlistSourceItemSourceDetailsBuilder {
        <WatchlistSourceItemSourceDetailsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistSourceItemSourceDetailsBuilder {
    automation: Option<TradeAutomation>,
    id: Option<String>,
    name: Option<String>,
    photo_id: Option<String>,
    source_details: Option<WatchlistSourceItemSourceDetailsSourceDetails>,
    r#type: Option<WatchlistSourceItemSourceDetailsType>,
}

impl WatchlistSourceItemSourceDetailsBuilder {
    pub fn automation(mut self, value: TradeAutomation) -> Self {
        self.automation = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn photo_id(mut self, value: impl Into<String>) -> Self {
        self.photo_id = Some(value.into());
        self
    }

    pub fn source_details(mut self, value: WatchlistSourceItemSourceDetailsSourceDetails) -> Self {
        self.source_details = Some(value);
        self
    }

    pub fn r#type(mut self, value: WatchlistSourceItemSourceDetailsType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistSourceItemSourceDetails`].
    /// This method will fail if any of the following fields are not set:
    /// - [`automation`](WatchlistSourceItemSourceDetailsBuilder::automation)
    /// - [`id`](WatchlistSourceItemSourceDetailsBuilder::id)
    /// - [`name`](WatchlistSourceItemSourceDetailsBuilder::name)
    /// - [`source_details`](WatchlistSourceItemSourceDetailsBuilder::source_details)
    /// - [`r#type`](WatchlistSourceItemSourceDetailsBuilder::r#type)
    pub fn build(self) -> Result<WatchlistSourceItemSourceDetails, BuildError> {
        Ok(WatchlistSourceItemSourceDetails {
            automation: self
                .automation
                .ok_or_else(|| BuildError::missing_field("automation"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            photo_id: self.photo_id,
            source_details: self
                .source_details
                .ok_or_else(|| BuildError::missing_field("source_details"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
