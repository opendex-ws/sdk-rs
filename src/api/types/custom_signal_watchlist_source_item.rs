pub use crate::prelude::*;

/// A caller from the requested custom integration. The source type is always INTEGRATION.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomSignalWatchlistSourceItem {
    #[serde(flatten)]
    pub integration_source_identity_fields: IntegrationSourceIdentity,
    /// Identifies a caller from a custom integration.
    pub r#type: CustomSignalWatchlistSourceItemType,
    /// Bot attribution visible to the requesting user for this integration caller.
    pub automation: CustomSignalTradeAutomation,
}

impl CustomSignalWatchlistSourceItem {
    pub fn builder() -> CustomSignalWatchlistSourceItemBuilder {
        <CustomSignalWatchlistSourceItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalWatchlistSourceItemBuilder {
    integration_source_identity_fields: Option<IntegrationSourceIdentity>,
    r#type: Option<CustomSignalWatchlistSourceItemType>,
    automation: Option<CustomSignalTradeAutomation>,
}

impl CustomSignalWatchlistSourceItemBuilder {
    pub fn integration_source_identity_fields(mut self, value: IntegrationSourceIdentity) -> Self {
        self.integration_source_identity_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: CustomSignalWatchlistSourceItemType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn automation(mut self, value: CustomSignalTradeAutomation) -> Self {
        self.automation = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalWatchlistSourceItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`integration_source_identity_fields`](CustomSignalWatchlistSourceItemBuilder::integration_source_identity_fields)
    /// - [`r#type`](CustomSignalWatchlistSourceItemBuilder::r#type)
    /// - [`automation`](CustomSignalWatchlistSourceItemBuilder::automation)
    pub fn build(self) -> Result<CustomSignalWatchlistSourceItem, BuildError> {
        Ok(CustomSignalWatchlistSourceItem {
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
