pub use crate::prelude::*;

/// WebSocket command that subscribes an authenticated client to live Telegram chat watchlist updates on the `watchlist:tg_chats` topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeWatchlistTgChatsCommand {
    /// Optional client-supplied correlation string, echoed unchanged in the `subscribed` acknowledgement or `error` response. The legacy `request_id` spelling is also accepted; no format or length constraint applies.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Topic to subscribe to; Invalid or unauthorized subscriptions return an error.
    pub topic: WsSubscribeWatchlistTgChatsCommandTopic,
    /// Command operation.
    pub r#type: WsSubscribeWatchlistTgChatsCommandType,
}

impl WsSubscribeWatchlistTgChatsCommand {
    pub fn builder() -> WsSubscribeWatchlistTgChatsCommandBuilder {
        <WsSubscribeWatchlistTgChatsCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistTgChatsCommandBuilder {
    request_id: Option<String>,
    topic: Option<WsSubscribeWatchlistTgChatsCommandTopic>,
    r#type: Option<WsSubscribeWatchlistTgChatsCommandType>,
}

impl WsSubscribeWatchlistTgChatsCommandBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeWatchlistTgChatsCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWatchlistTgChatsCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistTgChatsCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistTgChatsCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistTgChatsCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistTgChatsCommand, BuildError> {
        Ok(WsSubscribeWatchlistTgChatsCommand {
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
