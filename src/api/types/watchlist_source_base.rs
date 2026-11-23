pub use crate::prelude::*;

/// Common identity fields for a watchlist source.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WatchlistSourceBase {
    /// Identifier of the source: caller ID, Telegram filter UUID, list ID, or wallet-source ID.
    pub id: String,
    /// Display name of the source; for a TG source, this is the chat name.
    pub name: String,
    /// Identifier of the source's avatar image.
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
}

impl WatchlistSourceBase {
    pub fn builder() -> WatchlistSourceBaseBuilder {
        <WatchlistSourceBaseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistSourceBaseBuilder {
    id: Option<String>,
    name: Option<String>,
    photo_id: Option<String>,
}

impl WatchlistSourceBaseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn photo_id(mut self, value: impl Into<String>) -> Self {
        self.photo_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WatchlistSourceBase`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](WatchlistSourceBaseBuilder::id)
    /// - [`name`](WatchlistSourceBaseBuilder::name)
    pub fn build(self) -> Result<WatchlistSourceBase, BuildError> {
        Ok(WatchlistSourceBase {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            photo_id: self.photo_id,
        })
    }
}
