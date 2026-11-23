pub use crate::prelude::*;

/// Authenticated-user WebSocket update for a confirmed trade abort, containing the affected trade, abort details, lifecycle metadata, and emission time.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeAbortConfirmedUserTradeUpdateEvent {
    /// Contains the affected trade and details of the confirmed abort or cancellation.
    pub data: WsBroadcastTradeAbortConfirmedUserTradeUpdateEventData,
    /// Always `USER_TRADE_UPDATE` for this user trade update broadcast frame.
    pub event: WsBroadcastTradeAbortConfirmedUserTradeUpdateEventEvent,
    /// Identifies a confirmed trade-abort update, the trade IDs refreshed or removed from the user's trade view, and when the server emitted the frame. The lifecycle value is always `TRADE_ABORT_CONFIRMED`.
    pub meta: WsBroadcastTradeAbortConfirmedUserTradeUpdateEventMeta,
    /// Authenticated user's WebSocket topic, formatted as `user:{userId}`, where `{userId}` is the authenticated user's UUID.
    pub topic: String,
}

impl WsBroadcastTradeAbortConfirmedUserTradeUpdateEvent {
    pub fn builder() -> WsBroadcastTradeAbortConfirmedUserTradeUpdateEventBuilder {
        <WsBroadcastTradeAbortConfirmedUserTradeUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeAbortConfirmedUserTradeUpdateEventBuilder {
    data: Option<WsBroadcastTradeAbortConfirmedUserTradeUpdateEventData>,
    event: Option<WsBroadcastTradeAbortConfirmedUserTradeUpdateEventEvent>,
    meta: Option<WsBroadcastTradeAbortConfirmedUserTradeUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeAbortConfirmedUserTradeUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeAbortConfirmedUserTradeUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTradeAbortConfirmedUserTradeUpdateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeAbortConfirmedUserTradeUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeAbortConfirmedUserTradeUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeAbortConfirmedUserTradeUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeAbortConfirmedUserTradeUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeAbortConfirmedUserTradeUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeAbortConfirmedUserTradeUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeAbortConfirmedUserTradeUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeAbortConfirmedUserTradeUpdateEvent {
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
