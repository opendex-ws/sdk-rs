pub use crate::prelude::*;

/// Present for an INTEGRATION call. Contains `integrationId` plus the dynamic custom fields stored when the call was accepted. Values are strings, numeric values, booleans, or lists of strings or numbers. Optional keys can be absent. Active schema changes do not rewrite historical call metadata.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WatchlistCallItemCallerMeta {
    /// ID of the integration that accepted this call. Matches caller.integrationId.
    #[serde(rename = "integrationId")]
    pub integration_id: String,
}

impl WatchlistCallItemCallerMeta {
    pub fn builder() -> WatchlistCallItemCallerMetaBuilder {
        <WatchlistCallItemCallerMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistCallItemCallerMetaBuilder {
    integration_id: Option<String>,
}

impl WatchlistCallItemCallerMetaBuilder {
    pub fn integration_id(mut self, value: impl Into<String>) -> Self {
        self.integration_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WatchlistCallItemCallerMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`integration_id`](WatchlistCallItemCallerMetaBuilder::integration_id)
    pub fn build(self) -> Result<WatchlistCallItemCallerMeta, BuildError> {
        Ok(WatchlistCallItemCallerMeta {
            integration_id: self
                .integration_id
                .ok_or_else(|| BuildError::missing_field("integration_id"))?,
        })
    }
}
