pub use crate::prelude::*;

/// WebSocket message carrying `WATCHLIST_CALL` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsWatchlistCallEventMessage {
    pub data: WatchlistCallItem,
    /// Event type. Always `WATCHLIST_CALL`.
    pub event: WsWatchlistCallEventMessageEvent,
    pub meta: WatchlistCallTopicMeta,
    /// Watchlist topic on the emitted broadcast frame.
    pub topic: WsWatchlistCallEventMessageTopic,
}

impl WsWatchlistCallEventMessage {
    pub fn builder() -> WsWatchlistCallEventMessageBuilder {
        <WsWatchlistCallEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsWatchlistCallEventMessageBuilder {
    data: Option<WatchlistCallItem>,
    event: Option<WsWatchlistCallEventMessageEvent>,
    meta: Option<WatchlistCallTopicMeta>,
    topic: Option<WsWatchlistCallEventMessageTopic>,
}

impl WsWatchlistCallEventMessageBuilder {
    pub fn data(mut self, value: WatchlistCallItem) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsWatchlistCallEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WatchlistCallTopicMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: WsWatchlistCallEventMessageTopic) -> Self {
        self.topic = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsWatchlistCallEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsWatchlistCallEventMessageBuilder::data)
    /// - [`event`](WsWatchlistCallEventMessageBuilder::event)
    /// - [`meta`](WsWatchlistCallEventMessageBuilder::meta)
    /// - [`topic`](WsWatchlistCallEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsWatchlistCallEventMessage, BuildError> {
        Ok(WsWatchlistCallEventMessage {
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
