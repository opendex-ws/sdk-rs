pub use crate::prelude::*;

/// Full-state WebSocket frame for a subscribed watchlist ranking topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastWatchlistRankingEvent {
    /// The current full watchlist ranking response, including ranked items and cursor-pagination fields.
    pub data: WatchlistRankingResponse,
    /// Identifies this frame as a watchlist ranking update.
    pub event: WsBroadcastWatchlistRankingEventEvent,
    /// Metadata for the live ranking subscription window, including its identifier and subscribed end cursor.
    pub meta: LivecursorWindowMeta,
    /// The subscribed window’s base watchlist state topic. Ranking frames use `watchlist:ranking:<scope>`; source-catalog frames use `watchlist:sources:<scope>`. `<scope>` is one of `all`, `callers`, `tg`, `lists`, or `wallets`.
    pub topic: String,
}

impl WsBroadcastWatchlistRankingEvent {
    pub fn builder() -> WsBroadcastWatchlistRankingEventBuilder {
        <WsBroadcastWatchlistRankingEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastWatchlistRankingEventBuilder {
    data: Option<WatchlistRankingResponse>,
    event: Option<WsBroadcastWatchlistRankingEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastWatchlistRankingEventBuilder {
    pub fn data(mut self, value: WatchlistRankingResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastWatchlistRankingEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastWatchlistRankingEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastWatchlistRankingEventBuilder::data)
    /// - [`event`](WsBroadcastWatchlistRankingEventBuilder::event)
    /// - [`meta`](WsBroadcastWatchlistRankingEventBuilder::meta)
    /// - [`topic`](WsBroadcastWatchlistRankingEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastWatchlistRankingEvent, BuildError> {
        Ok(WsBroadcastWatchlistRankingEvent {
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
