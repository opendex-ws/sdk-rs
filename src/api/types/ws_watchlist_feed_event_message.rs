pub use crate::prelude::*;

/// WebSocket message carrying `WATCHLIST_FEED` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsWatchlistFeedEventMessage {
    pub data: WatchlistFeedResponse,
    /// Event type. Always `WATCHLIST_FEED`.
    pub event: WsWatchlistFeedEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Watchlist replacement-state livecursor topic.
    pub topic: WsWatchlistFeedEventMessageTopic,
}

impl WsWatchlistFeedEventMessage {
    pub fn builder() -> WsWatchlistFeedEventMessageBuilder {
        <WsWatchlistFeedEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsWatchlistFeedEventMessageBuilder {
    data: Option<WatchlistFeedResponse>,
    event: Option<WsWatchlistFeedEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<WsWatchlistFeedEventMessageTopic>,
}

impl WsWatchlistFeedEventMessageBuilder {
    pub fn data(mut self, value: WatchlistFeedResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsWatchlistFeedEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: LivecursorWindowMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: WsWatchlistFeedEventMessageTopic) -> Self {
        self.topic = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsWatchlistFeedEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsWatchlistFeedEventMessageBuilder::data)
    /// - [`event`](WsWatchlistFeedEventMessageBuilder::event)
    /// - [`meta`](WsWatchlistFeedEventMessageBuilder::meta)
    /// - [`topic`](WsWatchlistFeedEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsWatchlistFeedEventMessage, BuildError> {
        Ok(WsWatchlistFeedEventMessage {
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
