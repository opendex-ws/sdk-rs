pub use crate::prelude::*;

/// Authenticated v2 WebSocket notification for the USER_TRADES_UPDATE event when a swap reaches SWAP_FINALIZED. It provides refreshed visible trades for one active or completed trade-list scope.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeSwapFinalizedUserTradesUpdateEvent {
    /// Payload containing the trade records refreshed by the finalized swap and details identifying that swap.
    pub data: WsBroadcastTradeSwapFinalizedUserTradesUpdateEventData,
    /// Always `USER_TRADES_UPDATE` for this WebSocket broadcast frame.
    pub event: WsBroadcastTradeSwapFinalizedUserTradesUpdateEventEvent,
    /// Metadata for this SWAP_FINALIZED list update, identifying the affected trade-list scope, refreshed and removed trade IDs, and the frame emission time.
    pub meta: WsBroadcastTradeSwapFinalizedUserTradesUpdateEventMeta,
    /// Authenticated user-trades WebSocket topic for the user, formatted as `trades:{userId}`, where `userId` is the UUID in the authenticated user scope.
    pub topic: String,
}

impl WsBroadcastTradeSwapFinalizedUserTradesUpdateEvent {
    pub fn builder() -> WsBroadcastTradeSwapFinalizedUserTradesUpdateEventBuilder {
        <WsBroadcastTradeSwapFinalizedUserTradesUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSwapFinalizedUserTradesUpdateEventBuilder {
    data: Option<WsBroadcastTradeSwapFinalizedUserTradesUpdateEventData>,
    event: Option<WsBroadcastTradeSwapFinalizedUserTradesUpdateEventEvent>,
    meta: Option<WsBroadcastTradeSwapFinalizedUserTradesUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeSwapFinalizedUserTradesUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeSwapFinalizedUserTradesUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTradeSwapFinalizedUserTradesUpdateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeSwapFinalizedUserTradesUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSwapFinalizedUserTradesUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeSwapFinalizedUserTradesUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeSwapFinalizedUserTradesUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeSwapFinalizedUserTradesUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeSwapFinalizedUserTradesUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeSwapFinalizedUserTradesUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeSwapFinalizedUserTradesUpdateEvent {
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
