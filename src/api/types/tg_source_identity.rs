pub use crate::prelude::*;

/// Identifies a Telegram watchlist source. `id` is the Telegram filter UUID, and `filterId` repeats the same UUID as a string. `chatId` identifies the associated Telegram chat, `name` identifies the chat, and `photoId` may be `null`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TgSourceIdentity {
    #[serde(flatten)]
    pub watchlist_source_base_fields: WatchlistSourceBase,
    /// Telegram chat the source reads.
    #[serde(rename = "chatId")]
    pub chat_id: i64,
    /// Telegram filter UUID. Same value as `id`, and the key used in `watchlist:tg:{filterId}` topics.
    #[serde(rename = "filterId")]
    pub filter_id: String,
}

impl TgSourceIdentity {
    pub fn builder() -> TgSourceIdentityBuilder {
        <TgSourceIdentityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TgSourceIdentityBuilder {
    watchlist_source_base_fields: Option<WatchlistSourceBase>,
    chat_id: Option<i64>,
    filter_id: Option<String>,
}

impl TgSourceIdentityBuilder {
    pub fn watchlist_source_base_fields(mut self, value: WatchlistSourceBase) -> Self {
        self.watchlist_source_base_fields = Some(value);
        self
    }

    pub fn chat_id(mut self, value: i64) -> Self {
        self.chat_id = Some(value);
        self
    }

    pub fn filter_id(mut self, value: impl Into<String>) -> Self {
        self.filter_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TgSourceIdentity`].
    /// This method will fail if any of the following fields are not set:
    /// - [`watchlist_source_base_fields`](TgSourceIdentityBuilder::watchlist_source_base_fields)
    /// - [`chat_id`](TgSourceIdentityBuilder::chat_id)
    /// - [`filter_id`](TgSourceIdentityBuilder::filter_id)
    pub fn build(self) -> Result<TgSourceIdentity, BuildError> {
        Ok(TgSourceIdentity {
            watchlist_source_base_fields: self
                .watchlist_source_base_fields
                .ok_or_else(|| BuildError::missing_field("watchlist_source_base_fields"))?,
            chat_id: self
                .chat_id
                .ok_or_else(|| BuildError::missing_field("chat_id"))?,
            filter_id: self
                .filter_id
                .ok_or_else(|| BuildError::missing_field("filter_id"))?,
        })
    }
}
