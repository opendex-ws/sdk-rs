pub use crate::prelude::*;

/// Authenticated WebSocket frame containing the complete Telegram sender catalog for one chat. The event is `WATCHLIST_TG_CHAT_SENDERS`, published on the `watchlist:tg_chats:{chatId}:senders` topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastWatchlistTgChatSendersEvent {
    /// Complete, non-paginated list of Telegram senders for the subscribed chat.
    pub data: TgSendersResponse,
    /// Identifies this frame as a Telegram chat sender-catalog broadcast. Always `WATCHLIST_TG_CHAT_SENDERS`.
    pub event: WsBroadcastWatchlistTgChatSendersEventEvent,
    /// Metadata for the live Telegram sender catalog subscription, including its window identifier and subscribed end cursor.
    pub meta: LivecursorWindowMeta,
    /// Topic identifying the Telegram sender catalog for one chat, formatted as `watchlist:tg_chats:{chatId}:senders`, where `chatId` is a signed integer and may be negative.
    pub topic: String,
}

impl WsBroadcastWatchlistTgChatSendersEvent {
    pub fn builder() -> WsBroadcastWatchlistTgChatSendersEventBuilder {
        <WsBroadcastWatchlistTgChatSendersEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastWatchlistTgChatSendersEventBuilder {
    data: Option<TgSendersResponse>,
    event: Option<WsBroadcastWatchlistTgChatSendersEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastWatchlistTgChatSendersEventBuilder {
    pub fn data(mut self, value: TgSendersResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastWatchlistTgChatSendersEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastWatchlistTgChatSendersEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastWatchlistTgChatSendersEventBuilder::data)
    /// - [`event`](WsBroadcastWatchlistTgChatSendersEventBuilder::event)
    /// - [`meta`](WsBroadcastWatchlistTgChatSendersEventBuilder::meta)
    /// - [`topic`](WsBroadcastWatchlistTgChatSendersEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastWatchlistTgChatSendersEvent, BuildError> {
        Ok(WsBroadcastWatchlistTgChatSendersEvent {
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
