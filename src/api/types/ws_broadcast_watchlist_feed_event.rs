pub use crate::prelude::*;

/// Authoritative replacement snapshot for a subscribed watchlist livecursor window.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastWatchlistFeedEvent {
    /// Current replacement-state watchlist feed, including call items and cursor-pagination fields.
    pub data: WatchlistFeedResponse,
    /// Fixed event discriminator for a watchlist feed replacement snapshot: always `WATCHLIST_FEED`.
    pub event: WsBroadcastWatchlistFeedEventEvent,
    /// Metadata for the live subscription window, including its identifier and subscribed end cursor.
    pub meta: LivecursorWindowMeta,
    /// Canonical watchlist topic identifying the snapshot scope: `watchlist:all`; caller family or source (`watchlist:callers` or `watchlist:callers:{id}`); Telegram family or filter source (`watchlist:tg` or `watchlist:tg:{id}`); list family or source (`watchlist:lists` or `watchlist:lists:{id}`); or wallet family or source (`watchlist:wallets` or `watchlist:wallets:{id}`). It matches the subscribed base topic.
    pub topic: WsBroadcastWatchlistFeedEventTopic,
}

impl WsBroadcastWatchlistFeedEvent {
    pub fn builder() -> WsBroadcastWatchlistFeedEventBuilder {
        <WsBroadcastWatchlistFeedEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastWatchlistFeedEventBuilder {
    data: Option<WatchlistFeedResponse>,
    event: Option<WsBroadcastWatchlistFeedEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<WsBroadcastWatchlistFeedEventTopic>,
}

impl WsBroadcastWatchlistFeedEventBuilder {
    pub fn data(mut self, value: WatchlistFeedResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastWatchlistFeedEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: LivecursorWindowMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: WsBroadcastWatchlistFeedEventTopic) -> Self {
        self.topic = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastWatchlistFeedEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastWatchlistFeedEventBuilder::data)
    /// - [`event`](WsBroadcastWatchlistFeedEventBuilder::event)
    /// - [`meta`](WsBroadcastWatchlistFeedEventBuilder::meta)
    /// - [`topic`](WsBroadcastWatchlistFeedEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastWatchlistFeedEvent, BuildError> {
        Ok(WsBroadcastWatchlistFeedEvent {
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
