pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WatchlistListTriggerSourceZero {
    #[serde(flatten)]
    pub integration_source_identity_fields: IntegrationSourceIdentity,
    /// Identifies this as a custom integration source; always `INTEGRATION` in this variant.
    pub r#type: WatchlistListTriggerSourceZeroType,
}

impl WatchlistListTriggerSourceZero {
    pub fn builder() -> WatchlistListTriggerSourceZeroBuilder {
        <WatchlistListTriggerSourceZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistListTriggerSourceZeroBuilder {
    integration_source_identity_fields: Option<IntegrationSourceIdentity>,
    r#type: Option<WatchlistListTriggerSourceZeroType>,
}

impl WatchlistListTriggerSourceZeroBuilder {
    pub fn integration_source_identity_fields(mut self, value: IntegrationSourceIdentity) -> Self {
        self.integration_source_identity_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: WatchlistListTriggerSourceZeroType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistListTriggerSourceZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`integration_source_identity_fields`](WatchlistListTriggerSourceZeroBuilder::integration_source_identity_fields)
    /// - [`r#type`](WatchlistListTriggerSourceZeroBuilder::r#type)
    pub fn build(self) -> Result<WatchlistListTriggerSourceZero, BuildError> {
        Ok(WatchlistListTriggerSourceZero {
            integration_source_identity_fields: self
                .integration_source_identity_fields
                .ok_or_else(|| BuildError::missing_field("integration_source_identity_fields"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
