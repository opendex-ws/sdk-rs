pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WatchlistSourceItemFive {
    #[serde(flatten)]
    pub thesis_source_identity_fields: ThesisSourceIdentity,
    pub r#type: WatchlistSourceItemFiveType,
    pub automation: TradeAutomation,
}

impl WatchlistSourceItemFive {
    pub fn builder() -> WatchlistSourceItemFiveBuilder {
        <WatchlistSourceItemFiveBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistSourceItemFiveBuilder {
    thesis_source_identity_fields: Option<ThesisSourceIdentity>,
    r#type: Option<WatchlistSourceItemFiveType>,
    automation: Option<TradeAutomation>,
}

impl WatchlistSourceItemFiveBuilder {
    pub fn thesis_source_identity_fields(mut self, value: ThesisSourceIdentity) -> Self {
        self.thesis_source_identity_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: WatchlistSourceItemFiveType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn automation(mut self, value: TradeAutomation) -> Self {
        self.automation = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistSourceItemFive`].
    /// This method will fail if any of the following fields are not set:
    /// - [`thesis_source_identity_fields`](WatchlistSourceItemFiveBuilder::thesis_source_identity_fields)
    /// - [`r#type`](WatchlistSourceItemFiveBuilder::r#type)
    /// - [`automation`](WatchlistSourceItemFiveBuilder::automation)
    pub fn build(self) -> Result<WatchlistSourceItemFive, BuildError> {
        Ok(WatchlistSourceItemFive {
            thesis_source_identity_fields: self
                .thesis_source_identity_fields
                .ok_or_else(|| BuildError::missing_field("thesis_source_identity_fields"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            automation: self
                .automation
                .ok_or_else(|| BuildError::missing_field("automation"))?,
        })
    }
}
