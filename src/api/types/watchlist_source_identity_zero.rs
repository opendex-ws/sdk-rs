pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WatchlistSourceIdentityZero {
    #[serde(flatten)]
    pub integration_source_identity_fields: IntegrationSourceIdentity,
    /// Identifies this object as a custom integration source; always `INTEGRATION`.
    pub r#type: WatchlistSourceIdentityZeroType,
}

impl WatchlistSourceIdentityZero {
    pub fn builder() -> WatchlistSourceIdentityZeroBuilder {
        <WatchlistSourceIdentityZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistSourceIdentityZeroBuilder {
    integration_source_identity_fields: Option<IntegrationSourceIdentity>,
    r#type: Option<WatchlistSourceIdentityZeroType>,
}

impl WatchlistSourceIdentityZeroBuilder {
    pub fn integration_source_identity_fields(mut self, value: IntegrationSourceIdentity) -> Self {
        self.integration_source_identity_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: WatchlistSourceIdentityZeroType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistSourceIdentityZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`integration_source_identity_fields`](WatchlistSourceIdentityZeroBuilder::integration_source_identity_fields)
    /// - [`r#type`](WatchlistSourceIdentityZeroBuilder::r#type)
    pub fn build(self) -> Result<WatchlistSourceIdentityZero, BuildError> {
        Ok(WatchlistSourceIdentityZero {
            integration_source_identity_fields: self
                .integration_source_identity_fields
                .ok_or_else(|| BuildError::missing_field("integration_source_identity_fields"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
