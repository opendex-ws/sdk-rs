pub use crate::prelude::*;

/// Broadcast frame sent on the authenticated user-trades WebSocket topic after a trade target is added. The event is `USER_TRADES_UPDATE`; `meta.tradeUpdate` is `TARGET_ADDED`, and `data` contains refreshed trade records for the affected list scope and details of the added target.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeTargetAddedUserTradesUpdateEvent {
    /// Payload for a target-added trade update, including target-addition details and refreshed visible trades for one selected active or completed trade-list scope.
    pub data: WsBroadcastTradeTargetAddedUserTradesUpdateEventData,
    /// Identifies this WebSocket frame as a `USER_TRADES_UPDATE` event.
    pub event: WsBroadcastTradeTargetAddedUserTradesUpdateEventEvent,
    /// Metadata for a `TARGET_ADDED` user-trades update, including its emission timestamp, active or completed list scope, and trade IDs to refresh or remove. A single mutation may produce separate updates for the active and completed scopes.
    pub meta: WsBroadcastTradeTargetAddedUserTradesUpdateEventMeta,
    /// Authenticated user-trades WebSocket topic, formatted as `trades:{userId}`, where `userId` is the authenticated user's UUID. Access to this topic requires authentication.
    pub topic: String,
}

impl WsBroadcastTradeTargetAddedUserTradesUpdateEvent {
    pub fn builder() -> WsBroadcastTradeTargetAddedUserTradesUpdateEventBuilder {
        <WsBroadcastTradeTargetAddedUserTradesUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeTargetAddedUserTradesUpdateEventBuilder {
    data: Option<WsBroadcastTradeTargetAddedUserTradesUpdateEventData>,
    event: Option<WsBroadcastTradeTargetAddedUserTradesUpdateEventEvent>,
    meta: Option<WsBroadcastTradeTargetAddedUserTradesUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeTargetAddedUserTradesUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeTargetAddedUserTradesUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTradeTargetAddedUserTradesUpdateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeTargetAddedUserTradesUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeTargetAddedUserTradesUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeTargetAddedUserTradesUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeTargetAddedUserTradesUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeTargetAddedUserTradesUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeTargetAddedUserTradesUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeTargetAddedUserTradesUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeTargetAddedUserTradesUpdateEvent {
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
