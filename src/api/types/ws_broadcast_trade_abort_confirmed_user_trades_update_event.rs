pub use crate::prelude::*;

/// Broadcast frame confirming an aborted trade in the authenticated user's WebSocket trade stream.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeAbortConfirmedUserTradesUpdateEvent {
    /// Contains the trades affected by the confirmed abort or cancellation and details of that action.
    pub data: WsBroadcastTradeAbortConfirmedUserTradesUpdateEventData,
    /// Always `USER_TRADES_UPDATE` for this broadcast frame.
    pub event: WsBroadcastTradeAbortConfirmedUserTradesUpdateEventEvent,
    /// Metadata for a confirmed trade-abort update. The lifecycle action is `TRADE_ABORT_CONFIRMED`; the metadata identifies refreshed and removed trade IDs, whether the update applies to active or completed trades, and when it was emitted.
    pub meta: WsBroadcastTradeAbortConfirmedUserTradesUpdateEventMeta,
    /// Authenticated user trade topic for this frame, formatted as `trades:{userId}`, where `{userId}` is a UUID.
    pub topic: String,
}

impl WsBroadcastTradeAbortConfirmedUserTradesUpdateEvent {
    pub fn builder() -> WsBroadcastTradeAbortConfirmedUserTradesUpdateEventBuilder {
        <WsBroadcastTradeAbortConfirmedUserTradesUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeAbortConfirmedUserTradesUpdateEventBuilder {
    data: Option<WsBroadcastTradeAbortConfirmedUserTradesUpdateEventData>,
    event: Option<WsBroadcastTradeAbortConfirmedUserTradesUpdateEventEvent>,
    meta: Option<WsBroadcastTradeAbortConfirmedUserTradesUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeAbortConfirmedUserTradesUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeAbortConfirmedUserTradesUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(
        mut self,
        value: WsBroadcastTradeAbortConfirmedUserTradesUpdateEventEvent,
    ) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeAbortConfirmedUserTradesUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeAbortConfirmedUserTradesUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeAbortConfirmedUserTradesUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeAbortConfirmedUserTradesUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeAbortConfirmedUserTradesUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeAbortConfirmedUserTradesUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeAbortConfirmedUserTradesUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeAbortConfirmedUserTradesUpdateEvent {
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
