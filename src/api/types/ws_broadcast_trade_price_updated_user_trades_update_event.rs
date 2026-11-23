pub use crate::prelude::*;

/// Asynchronous authenticated WebSocket notification that a user's trade list was refreshed after a price update.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradePriceUpdatedUserTradesUpdateEvent {
    /// Payload for a price update. `trades` contains refreshed trade records; reconcile them using their IDs and `meta.tradeScope`, and handle removals listed in `meta.removedTradeIds`. `detail` is empty for this event.
    pub data: WsBroadcastTradePriceUpdatedUserTradesUpdateEventData,
    /// Always `USER_TRADES_UPDATE` for this user-trade-list broadcast frame.
    pub event: WsBroadcastTradePriceUpdatedUserTradesUpdateEventEvent,
    /// Metadata for a `PRICE_UPDATED` trade-list refresh, identifying the affected list scope, refreshed and removed trade IDs, and when the frame was emitted.
    pub meta: WsBroadcastTradePriceUpdatedUserTradesUpdateEventMeta,
    /// Authenticated user-trades topic in the form `trades:{userId}`, where `userId` is a UUID.
    pub topic: String,
}

impl WsBroadcastTradePriceUpdatedUserTradesUpdateEvent {
    pub fn builder() -> WsBroadcastTradePriceUpdatedUserTradesUpdateEventBuilder {
        <WsBroadcastTradePriceUpdatedUserTradesUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradePriceUpdatedUserTradesUpdateEventBuilder {
    data: Option<WsBroadcastTradePriceUpdatedUserTradesUpdateEventData>,
    event: Option<WsBroadcastTradePriceUpdatedUserTradesUpdateEventEvent>,
    meta: Option<WsBroadcastTradePriceUpdatedUserTradesUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradePriceUpdatedUserTradesUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradePriceUpdatedUserTradesUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTradePriceUpdatedUserTradesUpdateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradePriceUpdatedUserTradesUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradePriceUpdatedUserTradesUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradePriceUpdatedUserTradesUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradePriceUpdatedUserTradesUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradePriceUpdatedUserTradesUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradePriceUpdatedUserTradesUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradePriceUpdatedUserTradesUpdateEvent, BuildError> {
        Ok(WsBroadcastTradePriceUpdatedUserTradesUpdateEvent {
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
