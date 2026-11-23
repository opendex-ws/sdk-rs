pub use crate::prelude::*;

/// WebSocket broadcast notifying an authenticated user that a trade target was removed and the visible trade list was updated.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeTargetRemovedUserTradesUpdateEvent {
    /// Payload containing the current trades for the scope in `meta.tradeScope` and details of the completed `REMOVE_TARGET` action.
    pub data: WsBroadcastTradeTargetRemovedUserTradesUpdateEventData,
    /// Top-level event discriminator for a user-trades list update; always `USER_TRADES_UPDATE`.
    pub event: WsBroadcastTradeTargetRemovedUserTradesUpdateEventEvent,
    /// Metadata for this `TARGET_REMOVED` update, identifying refreshed and removed trades, the represented `ACTIVE` or `COMPLETED` list, and when the frame was emitted.
    pub meta: WsBroadcastTradeTargetRemovedUserTradesUpdateEventMeta,
    /// Authenticated user's trades topic, formatted as `trades:{userId}`, where `userId` is a UUID.
    pub topic: String,
}

impl WsBroadcastTradeTargetRemovedUserTradesUpdateEvent {
    pub fn builder() -> WsBroadcastTradeTargetRemovedUserTradesUpdateEventBuilder {
        <WsBroadcastTradeTargetRemovedUserTradesUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeTargetRemovedUserTradesUpdateEventBuilder {
    data: Option<WsBroadcastTradeTargetRemovedUserTradesUpdateEventData>,
    event: Option<WsBroadcastTradeTargetRemovedUserTradesUpdateEventEvent>,
    meta: Option<WsBroadcastTradeTargetRemovedUserTradesUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeTargetRemovedUserTradesUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeTargetRemovedUserTradesUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTradeTargetRemovedUserTradesUpdateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeTargetRemovedUserTradesUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeTargetRemovedUserTradesUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeTargetRemovedUserTradesUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeTargetRemovedUserTradesUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeTargetRemovedUserTradesUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeTargetRemovedUserTradesUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeTargetRemovedUserTradesUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeTargetRemovedUserTradesUpdateEvent {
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
