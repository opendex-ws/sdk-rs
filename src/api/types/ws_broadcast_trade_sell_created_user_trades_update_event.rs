pub use crate::prelude::*;

/// WebSocket broadcast frame notifying the authenticated user of a `SELL_CREATED` trade lifecycle event and an update to one active or completed trade-list scope.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeSellCreatedUserTradesUpdateEvent {
    /// Updated trade-list payload for the sell-created operation. `trades` contains the current trades for the scope identified by `meta.tradeScope` and may be empty; `detail` identifies the sell operation.
    pub data: WsBroadcastTradeSellCreatedUserTradesUpdateEventData,
    /// Wire event identifier for this list-refresh frame; always `USER_TRADES_UPDATE`.
    pub event: WsBroadcastTradeSellCreatedUserTradesUpdateEventEvent,
    /// Metadata for this `SELL_CREATED` user-trades update, identifying the active or completed list scope, refreshed and removed trade IDs, and the server emission timestamp.
    pub meta: WsBroadcastTradeSellCreatedUserTradesUpdateEventMeta,
    /// Authenticated user's trade-list stream topic, formatted as `trades:{userId}`, where `{userId}` is the authenticated user's UUID.
    pub topic: String,
}

impl WsBroadcastTradeSellCreatedUserTradesUpdateEvent {
    pub fn builder() -> WsBroadcastTradeSellCreatedUserTradesUpdateEventBuilder {
        <WsBroadcastTradeSellCreatedUserTradesUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSellCreatedUserTradesUpdateEventBuilder {
    data: Option<WsBroadcastTradeSellCreatedUserTradesUpdateEventData>,
    event: Option<WsBroadcastTradeSellCreatedUserTradesUpdateEventEvent>,
    meta: Option<WsBroadcastTradeSellCreatedUserTradesUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeSellCreatedUserTradesUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeSellCreatedUserTradesUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTradeSellCreatedUserTradesUpdateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeSellCreatedUserTradesUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSellCreatedUserTradesUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeSellCreatedUserTradesUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeSellCreatedUserTradesUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeSellCreatedUserTradesUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeSellCreatedUserTradesUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeSellCreatedUserTradesUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeSellCreatedUserTradesUpdateEvent {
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
