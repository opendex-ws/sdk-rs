pub use crate::prelude::*;

/// Broadcast frame sent on the authenticated user trades WebSocket topic when a trade target is updated.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeTargetUpdatedUserTradesUpdateEvent {
    /// Contains the visible trade rows affected by the target update and details of the requested and applied target change. The rows cover only the affected active or completed scope identified by `meta.tradeScope`, not the complete list; reconcile them using the affected and removed trade IDs in `meta`.
    pub data: WsBroadcastTradeTargetUpdatedUserTradesUpdateEventData,
    /// Event type. Always `USER_TRADES_UPDATE`.
    pub event: WsBroadcastTradeTargetUpdatedUserTradesUpdateEventEvent,
    /// Identifies the `TARGET_UPDATED` lifecycle, the affected and removed trade IDs, the emission timestamp, and whether the frame represents the ACTIVE or COMPLETED trade-list scope.
    pub meta: WsBroadcastTradeTargetUpdatedUserTradesUpdateEventMeta,
    /// Authenticated user trades topic in the form `trades:{userId}`, where `userId` is a UUID.
    pub topic: String,
}

impl WsBroadcastTradeTargetUpdatedUserTradesUpdateEvent {
    pub fn builder() -> WsBroadcastTradeTargetUpdatedUserTradesUpdateEventBuilder {
        <WsBroadcastTradeTargetUpdatedUserTradesUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeTargetUpdatedUserTradesUpdateEventBuilder {
    data: Option<WsBroadcastTradeTargetUpdatedUserTradesUpdateEventData>,
    event: Option<WsBroadcastTradeTargetUpdatedUserTradesUpdateEventEvent>,
    meta: Option<WsBroadcastTradeTargetUpdatedUserTradesUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeTargetUpdatedUserTradesUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeTargetUpdatedUserTradesUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTradeTargetUpdatedUserTradesUpdateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeTargetUpdatedUserTradesUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeTargetUpdatedUserTradesUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeTargetUpdatedUserTradesUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeTargetUpdatedUserTradesUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeTargetUpdatedUserTradesUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeTargetUpdatedUserTradesUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeTargetUpdatedUserTradesUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeTargetUpdatedUserTradesUpdateEvent {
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
