pub use crate::prelude::*;

/// User-scoped WebSocket frame reporting a confirmed swap and refreshed trades for one trade-list scope.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeSwapConfirmedUserTradesUpdateEvent {
    /// Payload containing the refreshed trade list and details of the confirmed swap. The list scope is specified by `meta.tradeScope`.
    pub data: WsBroadcastTradeSwapConfirmedUserTradesUpdateEventData,
    /// Identifies this frame as a user-trades list update.
    pub event: WsBroadcastTradeSwapConfirmedUserTradesUpdateEventEvent,
    /// Metadata for this swap-confirmed trade-list update, identifying the list scope, lifecycle, affected and removed trade IDs, and emission time.
    pub meta: WsBroadcastTradeSwapConfirmedUserTradesUpdateEventMeta,
    /// Authenticated user-trades topic in the form `trades:{userId}`, where `userId` is a UUID.
    pub topic: String,
}

impl WsBroadcastTradeSwapConfirmedUserTradesUpdateEvent {
    pub fn builder() -> WsBroadcastTradeSwapConfirmedUserTradesUpdateEventBuilder {
        <WsBroadcastTradeSwapConfirmedUserTradesUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSwapConfirmedUserTradesUpdateEventBuilder {
    data: Option<WsBroadcastTradeSwapConfirmedUserTradesUpdateEventData>,
    event: Option<WsBroadcastTradeSwapConfirmedUserTradesUpdateEventEvent>,
    meta: Option<WsBroadcastTradeSwapConfirmedUserTradesUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeSwapConfirmedUserTradesUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeSwapConfirmedUserTradesUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTradeSwapConfirmedUserTradesUpdateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeSwapConfirmedUserTradesUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSwapConfirmedUserTradesUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeSwapConfirmedUserTradesUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeSwapConfirmedUserTradesUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeSwapConfirmedUserTradesUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeSwapConfirmedUserTradesUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeSwapConfirmedUserTradesUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeSwapConfirmedUserTradesUpdateEvent {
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
