pub use crate::prelude::*;

/// WebSocket message carrying `WATCHLIST_RANKING` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsWatchlistRankingEventMessage {
    pub data: WatchlistRankingResponse,
    /// Event type. Always `WATCHLIST_RANKING`.
    pub event: WsWatchlistRankingEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Watchlist ranking full-state topic.
    pub topic: String,
}

impl WsWatchlistRankingEventMessage {
    pub fn builder() -> WsWatchlistRankingEventMessageBuilder {
        <WsWatchlistRankingEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsWatchlistRankingEventMessageBuilder {
    data: Option<WatchlistRankingResponse>,
    event: Option<WsWatchlistRankingEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsWatchlistRankingEventMessageBuilder {
    pub fn data(mut self, value: WatchlistRankingResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsWatchlistRankingEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsWatchlistRankingEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsWatchlistRankingEventMessageBuilder::data)
    /// - [`event`](WsWatchlistRankingEventMessageBuilder::event)
    /// - [`meta`](WsWatchlistRankingEventMessageBuilder::meta)
    /// - [`topic`](WsWatchlistRankingEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsWatchlistRankingEventMessage, BuildError> {
        Ok(WsWatchlistRankingEventMessage {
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
