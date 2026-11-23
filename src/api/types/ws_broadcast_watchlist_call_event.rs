pub use crate::prelude::*;

/// WebSocket broadcast frame for a watchlist call or call update. The event is always `WATCHLIST_CALL`; use `meta.eventType` to distinguish a new call from an update.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastWatchlistCallEvent {
    /// Watchlist token-call item emitted for the subscribed watchlist scope.
    pub data: WatchlistCallItem,
    /// Constant event name `WATCHLIST_CALL` for this watchlist WebSocket broadcast frame.
    pub event: WsBroadcastWatchlistCallEventEvent,
    /// Identifies the watchlist source family and subscription scope. The scope is `all`, `family`, or `source`; a source-specific subscription includes the applicable source identifier.
    pub meta: WatchlistCallTopicMeta,
    /// Topic for the stream carrying this frame: `watchlist:all`, a family topic (`watchlist:callers`, `watchlist:tg`, `watchlist:lists`, or `watchlist:wallets`), or a source topic. Caller source topics use `watchlist:callers:{id}`; TG, list, and wallet source topics use UUID identifiers.
    pub topic: WsBroadcastWatchlistCallEventTopic,
}

impl WsBroadcastWatchlistCallEvent {
    pub fn builder() -> WsBroadcastWatchlistCallEventBuilder {
        <WsBroadcastWatchlistCallEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastWatchlistCallEventBuilder {
    data: Option<WatchlistCallItem>,
    event: Option<WsBroadcastWatchlistCallEventEvent>,
    meta: Option<WatchlistCallTopicMeta>,
    topic: Option<WsBroadcastWatchlistCallEventTopic>,
}

impl WsBroadcastWatchlistCallEventBuilder {
    pub fn data(mut self, value: WatchlistCallItem) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastWatchlistCallEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WatchlistCallTopicMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: WsBroadcastWatchlistCallEventTopic) -> Self {
        self.topic = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastWatchlistCallEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastWatchlistCallEventBuilder::data)
    /// - [`event`](WsBroadcastWatchlistCallEventBuilder::event)
    /// - [`meta`](WsBroadcastWatchlistCallEventBuilder::meta)
    /// - [`topic`](WsBroadcastWatchlistCallEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastWatchlistCallEvent, BuildError> {
        Ok(WsBroadcastWatchlistCallEvent {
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
