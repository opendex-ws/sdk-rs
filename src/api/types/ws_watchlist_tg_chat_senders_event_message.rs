pub use crate::prelude::*;

/// WebSocket message carrying `WATCHLIST_TG_CHAT_SENDERS` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsWatchlistTgChatSendersEventMessage {
    pub data: TgSendersResponse,
    /// Event type. Always `WATCHLIST_TG_CHAT_SENDERS`.
    pub event: WsWatchlistTgChatSendersEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Per-chat Telegram sender catalog topic.
    pub topic: String,
}

impl WsWatchlistTgChatSendersEventMessage {
    pub fn builder() -> WsWatchlistTgChatSendersEventMessageBuilder {
        <WsWatchlistTgChatSendersEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsWatchlistTgChatSendersEventMessageBuilder {
    data: Option<TgSendersResponse>,
    event: Option<WsWatchlistTgChatSendersEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsWatchlistTgChatSendersEventMessageBuilder {
    pub fn data(mut self, value: TgSendersResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsWatchlistTgChatSendersEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: LivecursorWindowMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsWatchlistTgChatSendersEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsWatchlistTgChatSendersEventMessageBuilder::data)
    /// - [`event`](WsWatchlistTgChatSendersEventMessageBuilder::event)
    /// - [`meta`](WsWatchlistTgChatSendersEventMessageBuilder::meta)
    /// - [`topic`](WsWatchlistTgChatSendersEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsWatchlistTgChatSendersEventMessage, BuildError> {
        Ok(WsWatchlistTgChatSendersEventMessage {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            event: self
                .event
                .ok_or_else(|| BuildError::missing_field("event"))?,
            meta: self.meta.ok_or_else(|| BuildError::missing_field("meta"))?,
            topic: self
                .topic
                .ok_or_else(|| BuildError::missing_field("topic"))?,
        })
    }
}
