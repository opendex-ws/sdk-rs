pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WatchlistSourceItemZero {
    #[serde(flatten)]
    pub integration_source_identity_fields: IntegrationSourceIdentity,
    /// Identifies this item as a custom integration source; always `INTEGRATION`.
    pub r#type: WatchlistSourceItemZeroType,
    /// Current bot automation state for this integration caller source.
    pub automation: TradeAutomation,
}

impl WatchlistSourceItemZero {
    pub fn builder() -> WatchlistSourceItemZeroBuilder {
        <WatchlistSourceItemZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistSourceItemZeroBuilder {
    integration_source_identity_fields: Option<IntegrationSourceIdentity>,
    r#type: Option<WatchlistSourceItemZeroType>,
    automation: Option<TradeAutomation>,
}

impl WatchlistSourceItemZeroBuilder {
    pub fn integration_source_identity_fields(mut self, value: IntegrationSourceIdentity) -> Self {
        self.integration_source_identity_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: WatchlistSourceItemZeroType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn automation(mut self, value: TradeAutomation) -> Self {
        self.automation = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistSourceItemZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`integration_source_identity_fields`](WatchlistSourceItemZeroBuilder::integration_source_identity_fields)
    /// - [`r#type`](WatchlistSourceItemZeroBuilder::r#type)
    /// - [`automation`](WatchlistSourceItemZeroBuilder::automation)
    pub fn build(self) -> Result<WatchlistSourceItemZero, BuildError> {
        Ok(WatchlistSourceItemZero {
            integration_source_identity_fields: self
                .integration_source_identity_fields
                .ok_or_else(|| BuildError::missing_field("integration_source_identity_fields"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            automation: self
                .automation
                .ok_or_else(|| BuildError::missing_field("automation"))?,
        })
    }
}
