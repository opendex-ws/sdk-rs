pub use crate::prelude::*;

/// Asynchronous authenticated WebSocket notification for a `SELL_CREATED` trade lifecycle update. Use `data` for the current trade and sell details, and `meta` to reconcile affected trade IDs.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeSellCreatedUserTradeUpdateEvent {
    /// Payload containing the current trade state and the details of the sell operation that created or refreshed it.
    pub data: WsBroadcastTradeSellCreatedUserTradeUpdateEventData,
    /// Event type. Always `USER_TRADE_UPDATE`.
    pub event: WsBroadcastTradeSellCreatedUserTradeUpdateEventEvent,
    /// Metadata identifying the `SELL_CREATED` lifecycle update, affected and removed trade IDs, and the frame's emission timestamp.
    pub meta: WsBroadcastTradeSellCreatedUserTradeUpdateEventMeta,
    /// Authenticated per-user topic on which this frame is emitted, formatted as `user:{userId}`, where `userId` is a UUID.
    pub topic: String,
}

impl WsBroadcastTradeSellCreatedUserTradeUpdateEvent {
    pub fn builder() -> WsBroadcastTradeSellCreatedUserTradeUpdateEventBuilder {
        <WsBroadcastTradeSellCreatedUserTradeUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSellCreatedUserTradeUpdateEventBuilder {
    data: Option<WsBroadcastTradeSellCreatedUserTradeUpdateEventData>,
    event: Option<WsBroadcastTradeSellCreatedUserTradeUpdateEventEvent>,
    meta: Option<WsBroadcastTradeSellCreatedUserTradeUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeSellCreatedUserTradeUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeSellCreatedUserTradeUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTradeSellCreatedUserTradeUpdateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeSellCreatedUserTradeUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSellCreatedUserTradeUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeSellCreatedUserTradeUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeSellCreatedUserTradeUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeSellCreatedUserTradeUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeSellCreatedUserTradeUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeSellCreatedUserTradeUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeSellCreatedUserTradeUpdateEvent {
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
