pub use crate::prelude::*;

/// WebSocket message carrying `WATCHLIST_TG_CHATS` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsWatchlistTgChatsEventMessage {
    pub data: Vec<Vec_>,
    /// Event type. Always `WATCHLIST_TG_CHATS`.
    pub event: WsWatchlistTgChatsEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Authenticated user topic emitted as `user:{userId}`.
    pub topic: String,
}

impl WsWatchlistTgChatsEventMessage {
    pub fn builder() -> WsWatchlistTgChatsEventMessageBuilder {
        <WsWatchlistTgChatsEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsWatchlistTgChatsEventMessageBuilder {
    data: Option<Vec<Vec_>>,
    event: Option<WsWatchlistTgChatsEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsWatchlistTgChatsEventMessageBuilder {
    pub fn data(mut self, value: Vec<Vec_>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsWatchlistTgChatsEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsWatchlistTgChatsEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsWatchlistTgChatsEventMessageBuilder::data)
    /// - [`event`](WsWatchlistTgChatsEventMessageBuilder::event)
    /// - [`meta`](WsWatchlistTgChatsEventMessageBuilder::meta)
    /// - [`topic`](WsWatchlistTgChatsEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsWatchlistTgChatsEventMessage, BuildError> {
        Ok(WsWatchlistTgChatsEventMessage {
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
