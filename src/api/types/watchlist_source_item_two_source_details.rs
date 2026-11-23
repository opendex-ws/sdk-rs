pub use crate::prelude::*;

/// Telegram-specific metadata, including the chat type and filter definition.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WatchlistSourceItemTwoSourceDetails {
    /// Telegram chat classification: `GROUP`, `USER`, `BOT`, or `CHANNEL`. Supergroup status is not represented by this field.
    #[serde(rename = "chatType")]
    pub chat_type: TgChatType,
    /// Reusable Telegram message filter for this source, including message-type flags and optional sender and topic restrictions. Empty sender or topic arrays mean that the corresponding restriction is unrestricted.
    pub filter: TgChatFilter,
}

impl WatchlistSourceItemTwoSourceDetails {
    pub fn builder() -> WatchlistSourceItemTwoSourceDetailsBuilder {
        <WatchlistSourceItemTwoSourceDetailsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistSourceItemTwoSourceDetailsBuilder {
    chat_type: Option<TgChatType>,
    filter: Option<TgChatFilter>,
}

impl WatchlistSourceItemTwoSourceDetailsBuilder {
    pub fn chat_type(mut self, value: TgChatType) -> Self {
        self.chat_type = Some(value);
        self
    }

    pub fn filter(mut self, value: TgChatFilter) -> Self {
        self.filter = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistSourceItemTwoSourceDetails`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chat_type`](WatchlistSourceItemTwoSourceDetailsBuilder::chat_type)
    /// - [`filter`](WatchlistSourceItemTwoSourceDetailsBuilder::filter)
    pub fn build(self) -> Result<WatchlistSourceItemTwoSourceDetails, BuildError> {
        Ok(WatchlistSourceItemTwoSourceDetails {
            chat_type: self
                .chat_type
                .ok_or_else(|| BuildError::missing_field("chat_type"))?,
            filter: self
                .filter
                .ok_or_else(|| BuildError::missing_field("filter"))?,
        })
    }
}
