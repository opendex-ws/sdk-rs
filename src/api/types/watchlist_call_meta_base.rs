pub use crate::prelude::*;

/// Source metadata for watchlist and token-feed call or update frames.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WatchlistCallMetaBase {
    /// Identifier of the source represented by `sourceType`. The property is always present and is `null` when no source identifier is available.
    #[serde(rename = "sourceId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_id: Option<String>,
    /// What made the call: a built-in caller, a Telegram chat, a user list, or a copy-trade wallet.
    #[serde(rename = "sourceType")]
    pub source_type: WatchlistCallMetaBaseSourceType,
}

impl WatchlistCallMetaBase {
    pub fn builder() -> WatchlistCallMetaBaseBuilder {
        <WatchlistCallMetaBaseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistCallMetaBaseBuilder {
    source_id: Option<String>,
    source_type: Option<WatchlistCallMetaBaseSourceType>,
}

impl WatchlistCallMetaBaseBuilder {
    pub fn source_id(mut self, value: impl Into<String>) -> Self {
        self.source_id = Some(value.into());
        self
    }

    pub fn source_type(mut self, value: WatchlistCallMetaBaseSourceType) -> Self {
        self.source_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistCallMetaBase`].
    /// This method will fail if any of the following fields are not set:
    /// - [`source_type`](WatchlistCallMetaBaseBuilder::source_type)
    pub fn build(self) -> Result<WatchlistCallMetaBase, BuildError> {
        Ok(WatchlistCallMetaBase {
            source_id: self.source_id,
            source_type: self
                .source_type
                .ok_or_else(|| BuildError::missing_field("source_type"))?,
        })
    }
}
