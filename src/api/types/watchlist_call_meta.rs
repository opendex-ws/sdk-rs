pub use crate::prelude::*;

/// Metadata for a watchlist call or update event, including its event type, source family, optional source identifier, and subscription scope.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WatchlistCallMeta {
    #[serde(flatten)]
    pub watchlist_call_meta_base_fields: WatchlistCallMetaBase,
    /// Subscription scope represented by this event: `all` for all watchlist sources, `family` for one source family, or `source` for one specific source.
    pub scope: WatchlistCallMetaScope,
}

impl WatchlistCallMeta {
    pub fn builder() -> WatchlistCallMetaBuilder {
        <WatchlistCallMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistCallMetaBuilder {
    watchlist_call_meta_base_fields: Option<WatchlistCallMetaBase>,
    scope: Option<WatchlistCallMetaScope>,
}

impl WatchlistCallMetaBuilder {
    pub fn watchlist_call_meta_base_fields(mut self, value: WatchlistCallMetaBase) -> Self {
        self.watchlist_call_meta_base_fields = Some(value);
        self
    }

    pub fn scope(mut self, value: WatchlistCallMetaScope) -> Self {
        self.scope = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistCallMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`watchlist_call_meta_base_fields`](WatchlistCallMetaBuilder::watchlist_call_meta_base_fields)
    /// - [`scope`](WatchlistCallMetaBuilder::scope)
    pub fn build(self) -> Result<WatchlistCallMeta, BuildError> {
        Ok(WatchlistCallMeta {
            watchlist_call_meta_base_fields: self
                .watchlist_call_meta_base_fields
                .ok_or_else(|| BuildError::missing_field("watchlist_call_meta_base_fields"))?,
            scope: self
                .scope
                .ok_or_else(|| BuildError::missing_field("scope"))?,
        })
    }
}
