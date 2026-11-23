pub use crate::prelude::*;

/// WebSocket command that subscribes an authenticated client to live sender updates for one Telegram chat. Set `type` to `subscribe` and `topic` to `watchlist:tg_chats:{chatId}:senders`, replacing `{chatId}` with the signed 64-bit Telegram chat ID.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeWatchlistTgChatSendersCommand {
    /// Optional client-supplied correlation string, echoed unchanged in the `subscribed` acknowledgement or `error` response. The legacy `request_id` spelling is also accepted; no format or length constraint applies.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Topic for subscribing to live sender updates for one Telegram chat. Use `watchlist:tg_chats:{chatId}:senders`, replacing `{chatId}` with the signed decimal Telegram chat ID. Authentication is required, and the topic does not accept subscription parameters.
    pub topic: String,
    /// Command type.
    pub r#type: WsSubscribeWatchlistTgChatSendersCommandType,
}

impl WsSubscribeWatchlistTgChatSendersCommand {
    pub fn builder() -> WsSubscribeWatchlistTgChatSendersCommandBuilder {
        <WsSubscribeWatchlistTgChatSendersCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistTgChatSendersCommandBuilder {
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeWatchlistTgChatSendersCommandType>,
}

impl WsSubscribeWatchlistTgChatSendersCommandBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWatchlistTgChatSendersCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistTgChatSendersCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistTgChatSendersCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistTgChatSendersCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistTgChatSendersCommand, BuildError> {
        Ok(WsSubscribeWatchlistTgChatSendersCommand {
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
