pub use crate::prelude::*;

/// WebSocket command that subscribes the authenticated client to live topic updates for a Telegram chat. Set topic to `watchlist:tg_chats:{chatId}:topics`, replacing `{chatId}` with the numeric Telegram chat ID.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeWatchlistTgChatTopicsCommand {
    /// Optional client-supplied opaque identifier echoed in the subscription acknowledgement or error to correlate the result with this command.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Topic for the authenticated client’s Telegram chat forum-topic catalog. Use `watchlist:tg_chats:{chatId}:topics`, replacing `{chatId}` with the signed numeric Telegram chat ID, including its minus sign when applicable.
    pub topic: String,
    /// Command type.
    pub r#type: WsSubscribeWatchlistTgChatTopicsCommandType,
}

impl WsSubscribeWatchlistTgChatTopicsCommand {
    pub fn builder() -> WsSubscribeWatchlistTgChatTopicsCommandBuilder {
        <WsSubscribeWatchlistTgChatTopicsCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistTgChatTopicsCommandBuilder {
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeWatchlistTgChatTopicsCommandType>,
}

impl WsSubscribeWatchlistTgChatTopicsCommandBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWatchlistTgChatTopicsCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistTgChatTopicsCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistTgChatTopicsCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistTgChatTopicsCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistTgChatTopicsCommand, BuildError> {
        Ok(WsSubscribeWatchlistTgChatTopicsCommand {
            request_id: self.request_id,
            topic: self
                .topic
                .ok_or_else(|| BuildError::missing_field("topic"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
