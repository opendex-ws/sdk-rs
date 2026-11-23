pub use crate::prelude::*;

/// A WebSocket broadcast frame containing the latest watchlist call item for a subscribed token feed.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTokenFeedUpdateEvent {
    /// The complete watchlist call item affected by this update. Use its `id` to replace the stored item; this is not a partial patch.
    pub data: WatchlistCallItem,
    /// The fixed event name `TOKEN_FEED_UPDATE` for an updated item on a token-scoped watchlist feed.
    pub event: WsBroadcastTokenFeedUpdateEventEvent,
    /// Identifies the token and source context for this token-scoped watchlist-feed update, including the chain, token address, source type, and optional source identifier.
    pub meta: TokenWatchlistFeedMeta,
    /// The subscribed token-feed topic in the form `token:{chain}:{address}:feed`, identifying the chain and token address for this update.
    pub topic: String,
}

impl WsBroadcastTokenFeedUpdateEvent {
    pub fn builder() -> WsBroadcastTokenFeedUpdateEventBuilder {
        <WsBroadcastTokenFeedUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTokenFeedUpdateEventBuilder {
    data: Option<WatchlistCallItem>,
    event: Option<WsBroadcastTokenFeedUpdateEventEvent>,
    meta: Option<TokenWatchlistFeedMeta>,
    topic: Option<String>,
}

impl WsBroadcastTokenFeedUpdateEventBuilder {
    pub fn data(mut self, value: WatchlistCallItem) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTokenFeedUpdateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: TokenWatchlistFeedMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTokenFeedUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTokenFeedUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTokenFeedUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTokenFeedUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTokenFeedUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTokenFeedUpdateEvent, BuildError> {
        Ok(WsBroadcastTokenFeedUpdateEvent {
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
