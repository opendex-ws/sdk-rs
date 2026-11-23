pub use crate::prelude::*;

/// WebSocket message carrying `WATCHLIST_TG_CHAT_TOPICS` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsWatchlistTgChatTopicsEventMessage {
    pub data: TgTopicsResponse,
    /// Event type. Always `WATCHLIST_TG_CHAT_TOPICS`.
    pub event: WsWatchlistTgChatTopicsEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Per-chat Telegram forum-topic catalog topic.
    pub topic: String,
}

impl WsWatchlistTgChatTopicsEventMessage {
    pub fn builder() -> WsWatchlistTgChatTopicsEventMessageBuilder {
        <WsWatchlistTgChatTopicsEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsWatchlistTgChatTopicsEventMessageBuilder {
    data: Option<TgTopicsResponse>,
    event: Option<WsWatchlistTgChatTopicsEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsWatchlistTgChatTopicsEventMessageBuilder {
    pub fn data(mut self, value: TgTopicsResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsWatchlistTgChatTopicsEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsWatchlistTgChatTopicsEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsWatchlistTgChatTopicsEventMessageBuilder::data)
    /// - [`event`](WsWatchlistTgChatTopicsEventMessageBuilder::event)
    /// - [`meta`](WsWatchlistTgChatTopicsEventMessageBuilder::meta)
    /// - [`topic`](WsWatchlistTgChatTopicsEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsWatchlistTgChatTopicsEventMessage, BuildError> {
        Ok(WsWatchlistTgChatTopicsEventMessage {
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
