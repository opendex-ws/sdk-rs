pub use crate::prelude::*;

/// Live WebSocket frame for the authenticated user's `WATCHLIST_TG_CHATS` subscription, containing the current Telegram chat catalog and live-window metadata.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastWatchlistTgChatsEvent {
    /// Current full Telegram chat catalog for the authenticated user, ordered by chat name and then chat ID. Each record includes `chatId`, `chatName`, `chatType`, `photoId`, `isEnabled`, `isSuperGroup`, `pendingTask`, and `filter`; `photoId` is nullable, and `filter` is populated for enabled chats with an active filter and otherwise is `null`. Filter details can include flags, sender restrictions, and topic restrictions. The array is empty when no Telegram phone is stored.
    pub data: Vec<Vec_>,
    /// Identifies this frame as a Telegram chat catalog update; always `WATCHLIST_TG_CHATS`.
    pub event: WsBroadcastWatchlistTgChatsEventEvent,
    /// Live cursor-window metadata for the authenticated user's subscription. It includes `windowId`, `endCursor`, and an optional `startCursor`; these cursors are separate from pagination of the chat snapshot.
    pub meta: LivecursorWindowMeta,
    /// Authenticated user-scoped topic in the form `user:{userId}`, where `{userId}` is the user's UUID. Authentication is required to subscribe to and receive this topic.
    pub topic: String,
}

impl WsBroadcastWatchlistTgChatsEvent {
    pub fn builder() -> WsBroadcastWatchlistTgChatsEventBuilder {
        <WsBroadcastWatchlistTgChatsEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastWatchlistTgChatsEventBuilder {
    data: Option<Vec<Vec_>>,
    event: Option<WsBroadcastWatchlistTgChatsEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastWatchlistTgChatsEventBuilder {
    pub fn data(mut self, value: Vec<Vec_>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastWatchlistTgChatsEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastWatchlistTgChatsEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastWatchlistTgChatsEventBuilder::data)
    /// - [`event`](WsBroadcastWatchlistTgChatsEventBuilder::event)
    /// - [`meta`](WsBroadcastWatchlistTgChatsEventBuilder::meta)
    /// - [`topic`](WsBroadcastWatchlistTgChatsEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastWatchlistTgChatsEvent, BuildError> {
        Ok(WsBroadcastWatchlistTgChatsEvent {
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
