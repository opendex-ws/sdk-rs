pub use crate::prelude::*;

/// Server-to-client WebSocket frame for a `WATCHLIST_UPDATE` event. `topic` identifies the global, source-family, or source-specific subscription; `data` contains the complete updated watchlist call item; and `meta` describes the event, source, and scope.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastWatchlistUpdateEvent {
    /// Complete updated watchlist call item carried by this frame. Use its stable `id` to replace the corresponding local item rather than merging it as a patch.
    pub data: WatchlistCallItem,
    /// Fixed event name `WATCHLIST_UPDATE`, identifying this frame as a watchlist item update.
    pub event: WsBroadcastWatchlistUpdateEventEvent,
    /// Metadata for the update, including the `UPDATE` event kind, affected source family, optional source identifier, and subscription scope: `all`, `family`, or `source`.
    pub meta: WatchlistCallMeta,
    /// Topic that carried the update: `watchlist:all`, a family topic, or a source-specific topic for a caller, TG filter, list, or wallet.
    pub topic: WsBroadcastWatchlistUpdateEventTopic,
}

impl WsBroadcastWatchlistUpdateEvent {
    pub fn builder() -> WsBroadcastWatchlistUpdateEventBuilder {
        <WsBroadcastWatchlistUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastWatchlistUpdateEventBuilder {
    data: Option<WatchlistCallItem>,
    event: Option<WsBroadcastWatchlistUpdateEventEvent>,
    meta: Option<WatchlistCallMeta>,
    topic: Option<WsBroadcastWatchlistUpdateEventTopic>,
}

impl WsBroadcastWatchlistUpdateEventBuilder {
    pub fn data(mut self, value: WatchlistCallItem) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastWatchlistUpdateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WatchlistCallMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: WsBroadcastWatchlistUpdateEventTopic) -> Self {
        self.topic = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastWatchlistUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastWatchlistUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastWatchlistUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastWatchlistUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastWatchlistUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastWatchlistUpdateEvent, BuildError> {
        Ok(WsBroadcastWatchlistUpdateEvent {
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
