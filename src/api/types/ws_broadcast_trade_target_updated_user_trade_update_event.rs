pub use crate::prelude::*;

/// Authenticated WebSocket frame reporting that a trade target was updated.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeTargetUpdatedUserTradeUpdateEvent {
    /// Payload containing the refreshed active or completed trade and the completed target-update details.
    pub data: WsBroadcastTradeTargetUpdatedUserTradeUpdateEventData,
    /// Event name for this frame; always USER_TRADE_UPDATE.
    pub event: WsBroadcastTradeTargetUpdatedUserTradeUpdateEventEvent,
    /// Metadata identifying this target-updated lifecycle, the trade IDs refreshed or removed by the frame, and its emission time.
    pub meta: WsBroadcastTradeTargetUpdatedUserTradeUpdateEventMeta,
    /// Authenticated user topic for this frame, formatted as user:{userId}, where `userId` is a UUID.
    pub topic: String,
}

impl WsBroadcastTradeTargetUpdatedUserTradeUpdateEvent {
    pub fn builder() -> WsBroadcastTradeTargetUpdatedUserTradeUpdateEventBuilder {
        <WsBroadcastTradeTargetUpdatedUserTradeUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeTargetUpdatedUserTradeUpdateEventBuilder {
    data: Option<WsBroadcastTradeTargetUpdatedUserTradeUpdateEventData>,
    event: Option<WsBroadcastTradeTargetUpdatedUserTradeUpdateEventEvent>,
    meta: Option<WsBroadcastTradeTargetUpdatedUserTradeUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeTargetUpdatedUserTradeUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeTargetUpdatedUserTradeUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTradeTargetUpdatedUserTradeUpdateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeTargetUpdatedUserTradeUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeTargetUpdatedUserTradeUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeTargetUpdatedUserTradeUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeTargetUpdatedUserTradeUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeTargetUpdatedUserTradeUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeTargetUpdatedUserTradeUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeTargetUpdatedUserTradeUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeTargetUpdatedUserTradeUpdateEvent {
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
