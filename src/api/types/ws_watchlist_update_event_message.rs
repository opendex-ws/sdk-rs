pub use crate::prelude::*;

/// WebSocket message carrying `WATCHLIST_UPDATE` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsWatchlistUpdateEventMessage {
    pub data: WatchlistCallItem,
    /// Event type. Always `WATCHLIST_UPDATE`.
    pub event: WsWatchlistUpdateEventMessageEvent,
    pub meta: WatchlistCallMeta,
    /// Watchlist topic on the emitted broadcast frame.
    pub topic: WsWatchlistUpdateEventMessageTopic,
}

impl WsWatchlistUpdateEventMessage {
    pub fn builder() -> WsWatchlistUpdateEventMessageBuilder {
        <WsWatchlistUpdateEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsWatchlistUpdateEventMessageBuilder {
    data: Option<WatchlistCallItem>,
    event: Option<WsWatchlistUpdateEventMessageEvent>,
    meta: Option<WatchlistCallMeta>,
    topic: Option<WsWatchlistUpdateEventMessageTopic>,
}

impl WsWatchlistUpdateEventMessageBuilder {
    pub fn data(mut self, value: WatchlistCallItem) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsWatchlistUpdateEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WatchlistCallMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: WsWatchlistUpdateEventMessageTopic) -> Self {
        self.topic = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsWatchlistUpdateEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsWatchlistUpdateEventMessageBuilder::data)
    /// - [`event`](WsWatchlistUpdateEventMessageBuilder::event)
    /// - [`meta`](WsWatchlistUpdateEventMessageBuilder::meta)
    /// - [`topic`](WsWatchlistUpdateEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsWatchlistUpdateEventMessage, BuildError> {
        Ok(WsWatchlistUpdateEventMessage {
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
