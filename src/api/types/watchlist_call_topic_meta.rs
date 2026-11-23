pub use crate::prelude::*;

/// Metadata for the watchlist WebSocket topic that produced a call event, including its source family, source identity when available, and subscription scope.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WatchlistCallTopicMeta {
    /// Reach of the topic: `all`, `family`, or `source`.
    pub scope: WatchlistCallTopicMetaScope,
    /// Identifier of the source, read according to `sourceType`. `null` when no source identity is available.
    #[serde(rename = "sourceId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_id: Option<String>,
    /// Source family that produced the token call: `CALLER`, `TG`, `LIST`, or `WALLET`.
    #[serde(rename = "sourceType")]
    pub source_type: WatchlistCallTopicMetaSourceType,
}

impl WatchlistCallTopicMeta {
    pub fn builder() -> WatchlistCallTopicMetaBuilder {
        <WatchlistCallTopicMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistCallTopicMetaBuilder {
    scope: Option<WatchlistCallTopicMetaScope>,
    source_id: Option<String>,
    source_type: Option<WatchlistCallTopicMetaSourceType>,
}

impl WatchlistCallTopicMetaBuilder {
    pub fn scope(mut self, value: WatchlistCallTopicMetaScope) -> Self {
        self.scope = Some(value);
        self
    }

    pub fn source_id(mut self, value: impl Into<String>) -> Self {
        self.source_id = Some(value.into());
        self
    }

    pub fn source_type(mut self, value: WatchlistCallTopicMetaSourceType) -> Self {
        self.source_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistCallTopicMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`scope`](WatchlistCallTopicMetaBuilder::scope)
    /// - [`source_type`](WatchlistCallTopicMetaBuilder::source_type)
    pub fn build(self) -> Result<WatchlistCallTopicMeta, BuildError> {
        Ok(WatchlistCallTopicMeta {
            scope: self
                .scope
                .ok_or_else(|| BuildError::missing_field("scope"))?,
            source_id: self.source_id,
            source_type: self
                .source_type
                .ok_or_else(|| BuildError::missing_field("source_type"))?,
        })
    }
}
