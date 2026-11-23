pub use crate::prelude::*;

/// WebSocket message carrying `WATCHLIST_SOURCES` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsWatchlistSourcesEventMessage {
    pub data: WatchlistSourcesResponse,
    /// Event type. Always `WATCHLIST_SOURCES`.
    pub event: WsWatchlistSourcesEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Watchlist source-catalog full-state topic.
    pub topic: String,
}

impl WsWatchlistSourcesEventMessage {
    pub fn builder() -> WsWatchlistSourcesEventMessageBuilder {
        <WsWatchlistSourcesEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsWatchlistSourcesEventMessageBuilder {
    data: Option<WatchlistSourcesResponse>,
    event: Option<WsWatchlistSourcesEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsWatchlistSourcesEventMessageBuilder {
    pub fn data(mut self, value: WatchlistSourcesResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsWatchlistSourcesEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsWatchlistSourcesEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsWatchlistSourcesEventMessageBuilder::data)
    /// - [`event`](WsWatchlistSourcesEventMessageBuilder::event)
    /// - [`meta`](WsWatchlistSourcesEventMessageBuilder::meta)
    /// - [`topic`](WsWatchlistSourcesEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsWatchlistSourcesEventMessage, BuildError> {
        Ok(WsWatchlistSourcesEventMessage {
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
