pub use crate::prelude::*;

/// Authenticated WebSocket broadcast frame notifying the client that a trade target was reached.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeTargetMetUserTradeUpdateEvent {
    /// Payload containing the refreshed trade record and details of the target-met update.
    pub data: WsBroadcastTradeTargetMetUserTradeUpdateEventData,
    /// Identifies the broadcast frame as a `USER_TRADE_UPDATE` event.
    pub event: WsBroadcastTradeTargetMetUserTradeUpdateEventEvent,
    /// Metadata identifying the TARGET_MET update, its emission time, and trade IDs whose records were refreshed or removed.
    pub meta: WsBroadcastTradeTargetMetUserTradeUpdateEventMeta,
    /// Authenticated user topic for this frame, formatted as `user:{userId}`, where `userId` is the user's UUID.
    pub topic: String,
}

impl WsBroadcastTradeTargetMetUserTradeUpdateEvent {
    pub fn builder() -> WsBroadcastTradeTargetMetUserTradeUpdateEventBuilder {
        <WsBroadcastTradeTargetMetUserTradeUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeTargetMetUserTradeUpdateEventBuilder {
    data: Option<WsBroadcastTradeTargetMetUserTradeUpdateEventData>,
    event: Option<WsBroadcastTradeTargetMetUserTradeUpdateEventEvent>,
    meta: Option<WsBroadcastTradeTargetMetUserTradeUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeTargetMetUserTradeUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeTargetMetUserTradeUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTradeTargetMetUserTradeUpdateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeTargetMetUserTradeUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeTargetMetUserTradeUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeTargetMetUserTradeUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeTargetMetUserTradeUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeTargetMetUserTradeUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeTargetMetUserTradeUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeTargetMetUserTradeUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeTargetMetUserTradeUpdateEvent {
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
