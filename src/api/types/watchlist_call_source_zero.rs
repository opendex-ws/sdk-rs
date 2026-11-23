pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WatchlistCallSourceZero {
    #[serde(flatten)]
    pub integration_source_identity_fields: IntegrationSourceIdentity,
    /// Indicates that a custom integration generated the call. This value is `INTEGRATION`.
    pub r#type: WatchlistCallSourceZeroType,
}

impl WatchlistCallSourceZero {
    pub fn builder() -> WatchlistCallSourceZeroBuilder {
        <WatchlistCallSourceZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistCallSourceZeroBuilder {
    integration_source_identity_fields: Option<IntegrationSourceIdentity>,
    r#type: Option<WatchlistCallSourceZeroType>,
}

impl WatchlistCallSourceZeroBuilder {
    pub fn integration_source_identity_fields(mut self, value: IntegrationSourceIdentity) -> Self {
        self.integration_source_identity_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: WatchlistCallSourceZeroType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistCallSourceZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`integration_source_identity_fields`](WatchlistCallSourceZeroBuilder::integration_source_identity_fields)
    /// - [`r#type`](WatchlistCallSourceZeroBuilder::r#type)
    pub fn build(self) -> Result<WatchlistCallSourceZero, BuildError> {
        Ok(WatchlistCallSourceZero {
            integration_source_identity_fields: self
                .integration_source_identity_fields
                .ok_or_else(|| BuildError::missing_field("integration_source_identity_fields"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
