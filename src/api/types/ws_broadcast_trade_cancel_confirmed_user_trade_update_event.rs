pub use crate::prelude::*;

/// Broadcast frame confirming cancellation of a trade on the authenticated user's v2 WebSocket topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeCancelConfirmedUserTradeUpdateEvent {
    /// Payload for a `TRADE_CANCEL_CONFIRMED` user trade update. It contains `detail` with the cancellation action, associated swap IDs, and whether tracking stopped; this event does not include a `trade` field.
    pub data: WsBroadcastTradeCancelConfirmedUserTradeUpdateEventData,
    /// Always `USER_TRADE_UPDATE` for this broadcast frame.
    pub event: WsBroadcastTradeCancelConfirmedUserTradeUpdateEventEvent,
    /// Metadata identifying the confirmed cancellation lifecycle, affected and removed trade IDs, and the server emission time. For this hidden update, `affectedTradeIds` is empty and `removedTradeIds` identifies canceled trades removed from the represented user-trade view.
    pub meta: WsBroadcastTradeCancelConfirmedUserTradeUpdateEventMeta,
    /// Authenticated user WebSocket topic formatted as `user:{userId}`. `{userId}` is the associated user identifier rendered as 36 hexadecimal-and-hyphen characters.
    pub topic: String,
}

impl WsBroadcastTradeCancelConfirmedUserTradeUpdateEvent {
    pub fn builder() -> WsBroadcastTradeCancelConfirmedUserTradeUpdateEventBuilder {
        <WsBroadcastTradeCancelConfirmedUserTradeUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeCancelConfirmedUserTradeUpdateEventBuilder {
    data: Option<WsBroadcastTradeCancelConfirmedUserTradeUpdateEventData>,
    event: Option<WsBroadcastTradeCancelConfirmedUserTradeUpdateEventEvent>,
    meta: Option<WsBroadcastTradeCancelConfirmedUserTradeUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeCancelConfirmedUserTradeUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeCancelConfirmedUserTradeUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(
        mut self,
        value: WsBroadcastTradeCancelConfirmedUserTradeUpdateEventEvent,
    ) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeCancelConfirmedUserTradeUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeCancelConfirmedUserTradeUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeCancelConfirmedUserTradeUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeCancelConfirmedUserTradeUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeCancelConfirmedUserTradeUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeCancelConfirmedUserTradeUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeCancelConfirmedUserTradeUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeCancelConfirmedUserTradeUpdateEvent {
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
