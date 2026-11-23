pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WatchlistSourceItemTwo {
    #[serde(flatten)]
    pub tg_source_identity_fields: TgSourceIdentity,
    /// Identifies this item as a `TG` (Telegram) source.
    pub r#type: WatchlistSourceItemTwoType,
    pub automation: TradeAutomation,
    /// Telegram-specific metadata, including the chat type and filter definition.
    #[serde(rename = "sourceDetails")]
    pub source_details: WatchlistSourceItemTwoSourceDetails,
}

impl WatchlistSourceItemTwo {
    pub fn builder() -> WatchlistSourceItemTwoBuilder {
        <WatchlistSourceItemTwoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistSourceItemTwoBuilder {
    tg_source_identity_fields: Option<TgSourceIdentity>,
    r#type: Option<WatchlistSourceItemTwoType>,
    automation: Option<TradeAutomation>,
    source_details: Option<WatchlistSourceItemTwoSourceDetails>,
}

impl WatchlistSourceItemTwoBuilder {
    pub fn tg_source_identity_fields(mut self, value: TgSourceIdentity) -> Self {
        self.tg_source_identity_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: WatchlistSourceItemTwoType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn automation(mut self, value: TradeAutomation) -> Self {
        self.automation = Some(value);
        self
    }

    pub fn source_details(mut self, value: WatchlistSourceItemTwoSourceDetails) -> Self {
        self.source_details = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistSourceItemTwo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`tg_source_identity_fields`](WatchlistSourceItemTwoBuilder::tg_source_identity_fields)
    /// - [`r#type`](WatchlistSourceItemTwoBuilder::r#type)
    /// - [`automation`](WatchlistSourceItemTwoBuilder::automation)
    /// - [`source_details`](WatchlistSourceItemTwoBuilder::source_details)
    pub fn build(self) -> Result<WatchlistSourceItemTwo, BuildError> {
        Ok(WatchlistSourceItemTwo {
            tg_source_identity_fields: self
                .tg_source_identity_fields
                .ok_or_else(|| BuildError::missing_field("tg_source_identity_fields"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            automation: self
                .automation
                .ok_or_else(|| BuildError::missing_field("automation"))?,
            source_details: self
                .source_details
                .ok_or_else(|| BuildError::missing_field("source_details"))?,
        })
    }
}
