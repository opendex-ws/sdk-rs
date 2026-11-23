pub use crate::prelude::*;

/// Custom field values stored when this call was accepted, together with `integrationId`. Values retain their original types. Optional fields can be absent. Later schema changes do not rewrite these values.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CustomSignalWatchlistCallItemCallerMeta {
    /// The integration that accepted the call. Matches caller.integrationId.
    #[serde(rename = "integrationId")]
    pub integration_id: String,
}

impl CustomSignalWatchlistCallItemCallerMeta {
    pub fn builder() -> CustomSignalWatchlistCallItemCallerMetaBuilder {
        <CustomSignalWatchlistCallItemCallerMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalWatchlistCallItemCallerMetaBuilder {
    integration_id: Option<String>,
}

impl CustomSignalWatchlistCallItemCallerMetaBuilder {
    pub fn integration_id(mut self, value: impl Into<String>) -> Self {
        self.integration_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalWatchlistCallItemCallerMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`integration_id`](CustomSignalWatchlistCallItemCallerMetaBuilder::integration_id)
    pub fn build(self) -> Result<CustomSignalWatchlistCallItemCallerMeta, BuildError> {
        Ok(CustomSignalWatchlistCallItemCallerMeta {
            integration_id: self
                .integration_id
                .ok_or_else(|| BuildError::missing_field("integration_id"))?,
        })
    }
}
