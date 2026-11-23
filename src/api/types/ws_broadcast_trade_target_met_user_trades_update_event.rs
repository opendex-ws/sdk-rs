pub use crate::prelude::*;

/// Authenticated user-trades WebSocket frame reporting that a trade target was met.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeTargetMetUserTradesUpdateEvent {
    /// Payload containing the target-met details and affected trades.
    pub data: WsBroadcastTradeTargetMetUserTradesUpdateEventData,
    /// Event name for this frame; always `USER_TRADES_UPDATE`.
    pub event: WsBroadcastTradeTargetMetUserTradesUpdateEventEvent,
    /// Metadata identifying the TARGET_MET lifecycle, emission time, list scope, and trade IDs refreshed or removed by this frame. Each frame represents one active or completed trade-list scope.
    pub meta: WsBroadcastTradeTargetMetUserTradesUpdateEventMeta,
    /// Authenticated user-trades topic for the user, formatted as `trades:{userId}`, where `userId` is a UUID.
    pub topic: String,
}

impl WsBroadcastTradeTargetMetUserTradesUpdateEvent {
    pub fn builder() -> WsBroadcastTradeTargetMetUserTradesUpdateEventBuilder {
        <WsBroadcastTradeTargetMetUserTradesUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeTargetMetUserTradesUpdateEventBuilder {
    data: Option<WsBroadcastTradeTargetMetUserTradesUpdateEventData>,
    event: Option<WsBroadcastTradeTargetMetUserTradesUpdateEventEvent>,
    meta: Option<WsBroadcastTradeTargetMetUserTradesUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeTargetMetUserTradesUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeTargetMetUserTradesUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTradeTargetMetUserTradesUpdateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeTargetMetUserTradesUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeTargetMetUserTradesUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeTargetMetUserTradesUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeTargetMetUserTradesUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeTargetMetUserTradesUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeTargetMetUserTradesUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeTargetMetUserTradesUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeTargetMetUserTradesUpdateEvent {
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
