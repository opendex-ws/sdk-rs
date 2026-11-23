pub use crate::prelude::*;

/// Selects the Telegram chat whose sender or forum-topic catalog is loaded for a watchlist request.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TgChatCatalogPageSource {
    /// Telegram chat whose catalog to load. The caller must own the chat and have Telegram connected.
    #[serde(rename = "chatId")]
    pub chat_id: i64,
}

impl TgChatCatalogPageSource {
    pub fn builder() -> TgChatCatalogPageSourceBuilder {
        <TgChatCatalogPageSourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TgChatCatalogPageSourceBuilder {
    chat_id: Option<i64>,
}

impl TgChatCatalogPageSourceBuilder {
    pub fn chat_id(mut self, value: i64) -> Self {
        self.chat_id = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TgChatCatalogPageSource`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chat_id`](TgChatCatalogPageSourceBuilder::chat_id)
    pub fn build(self) -> Result<TgChatCatalogPageSource, BuildError> {
        Ok(TgChatCatalogPageSource {
            chat_id: self
                .chat_id
                .ok_or_else(|| BuildError::missing_field("chat_id"))?,
        })
    }
}
