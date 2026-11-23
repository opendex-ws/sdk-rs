pub use crate::prelude::*;

/// Authenticated v2 WebSocket notification for a user's trade when a swap reaches the `SWAP_FINALIZED` lifecycle stage. The frame contains the refreshed trade, finalization details, and metadata for reconciling affected records.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeSwapFinalizedUserTradeUpdateEvent {
    /// Payload containing the refreshed active or completed trade and details identifying the swap finalization, including the finalized trade ID.
    pub data: WsBroadcastTradeSwapFinalizedUserTradeUpdateEventData,
    /// Fixed event name for this frame: `USER_TRADE_UPDATE`.
    pub event: WsBroadcastTradeSwapFinalizedUserTradeUpdateEventEvent,
    /// Metadata identifying this `SWAP_FINALIZED` update, the trade IDs refreshed or removed by the frame, and when the server emitted it.
    pub meta: WsBroadcastTradeSwapFinalizedUserTradeUpdateEventMeta,
    /// Authenticated user's WebSocket topic in the form `user:{userId}`, where `userId` is a UUID.
    pub topic: String,
}

impl WsBroadcastTradeSwapFinalizedUserTradeUpdateEvent {
    pub fn builder() -> WsBroadcastTradeSwapFinalizedUserTradeUpdateEventBuilder {
        <WsBroadcastTradeSwapFinalizedUserTradeUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSwapFinalizedUserTradeUpdateEventBuilder {
    data: Option<WsBroadcastTradeSwapFinalizedUserTradeUpdateEventData>,
    event: Option<WsBroadcastTradeSwapFinalizedUserTradeUpdateEventEvent>,
    meta: Option<WsBroadcastTradeSwapFinalizedUserTradeUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeSwapFinalizedUserTradeUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeSwapFinalizedUserTradeUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTradeSwapFinalizedUserTradeUpdateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeSwapFinalizedUserTradeUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSwapFinalizedUserTradeUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeSwapFinalizedUserTradeUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeSwapFinalizedUserTradeUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeSwapFinalizedUserTradeUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeSwapFinalizedUserTradeUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeSwapFinalizedUserTradeUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeSwapFinalizedUserTradeUpdateEvent {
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
