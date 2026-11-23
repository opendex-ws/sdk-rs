pub use crate::prelude::*;

/// Broadcast frame on the authenticated user WebSocket topic reporting that a trade target was removed.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeTargetRemovedUserTradeUpdateEvent {
    /// Payload for a `TARGET_REMOVED` user trade update, containing the refreshed trade and details of the removed target.
    pub data: WsBroadcastTradeTargetRemovedUserTradeUpdateEventData,
    /// Always `USER_TRADE_UPDATE` for this user trade-update frame. Use `meta.tradeUpdate` (`TARGET_REMOVED`) to identify the target-removal lifecycle.
    pub event: WsBroadcastTradeTargetRemovedUserTradeUpdateEventEvent,
    /// Metadata for this `TARGET_REMOVED` update, including trade IDs refreshed by the frame, trade IDs removed from the subscribed list scope, and the emission timestamp.
    pub meta: WsBroadcastTradeTargetRemovedUserTradeUpdateEventMeta,
    /// Private authenticated-user WebSocket topic for this frame, formatted as `user:{userId}`, where `userId` is the authenticated user’s UUID.
    pub topic: String,
}

impl WsBroadcastTradeTargetRemovedUserTradeUpdateEvent {
    pub fn builder() -> WsBroadcastTradeTargetRemovedUserTradeUpdateEventBuilder {
        <WsBroadcastTradeTargetRemovedUserTradeUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeTargetRemovedUserTradeUpdateEventBuilder {
    data: Option<WsBroadcastTradeTargetRemovedUserTradeUpdateEventData>,
    event: Option<WsBroadcastTradeTargetRemovedUserTradeUpdateEventEvent>,
    meta: Option<WsBroadcastTradeTargetRemovedUserTradeUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeTargetRemovedUserTradeUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeTargetRemovedUserTradeUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTradeTargetRemovedUserTradeUpdateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeTargetRemovedUserTradeUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeTargetRemovedUserTradeUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeTargetRemovedUserTradeUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeTargetRemovedUserTradeUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeTargetRemovedUserTradeUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeTargetRemovedUserTradeUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeTargetRemovedUserTradeUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeTargetRemovedUserTradeUpdateEvent {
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
