pub use crate::prelude::*;

/// Server-to-client WebSocket frame for a `WATCHLIST_TG_CHAT_TOPICS` subscription, containing the complete forum-topic catalog for one Telegram chat.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastWatchlistTgChatTopicsEvent {
    /// Complete forum-topic catalog for the Telegram chat, delivered as a whole rather than paginated.
    pub data: TgTopicsResponse,
    /// Always `WATCHLIST_TG_CHAT_TOPICS`; identifies this frame as a Telegram forum-topic catalog broadcast.
    pub event: WsBroadcastWatchlistTgChatTopicsEventEvent,
    /// Metadata for the subscription's live cursor window. `endCursor` is the subscribed end selector and is separate from the pagination metadata in `data`.
    pub meta: LivecursorWindowMeta,
    /// Subscription topic for one Telegram chat's forum-topic catalog, in the form `watchlist:tg_chats:{chatId}:topics`; `chatId` is an integer and may be negative.
    pub topic: String,
}

impl WsBroadcastWatchlistTgChatTopicsEvent {
    pub fn builder() -> WsBroadcastWatchlistTgChatTopicsEventBuilder {
        <WsBroadcastWatchlistTgChatTopicsEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastWatchlistTgChatTopicsEventBuilder {
    data: Option<TgTopicsResponse>,
    event: Option<WsBroadcastWatchlistTgChatTopicsEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastWatchlistTgChatTopicsEventBuilder {
    pub fn data(mut self, value: TgTopicsResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastWatchlistTgChatTopicsEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastWatchlistTgChatTopicsEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastWatchlistTgChatTopicsEventBuilder::data)
    /// - [`event`](WsBroadcastWatchlistTgChatTopicsEventBuilder::event)
    /// - [`meta`](WsBroadcastWatchlistTgChatTopicsEventBuilder::meta)
    /// - [`topic`](WsBroadcastWatchlistTgChatTopicsEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastWatchlistTgChatTopicsEvent, BuildError> {
        Ok(WsBroadcastWatchlistTgChatTopicsEvent {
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
