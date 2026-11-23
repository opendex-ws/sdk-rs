pub use crate::prelude::*;

/// Authenticated asynchronous WebSocket broadcast on the user’s `trades:{userId}` topic after a trade cancellation is confirmed. The `USER_TRADES_UPDATE` frame includes cancellation details, refreshed trades, and metadata identifying the affected trade-list scope and IDs.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeCancelConfirmedUserTradesUpdateEvent {
    /// Payload containing the complete refreshed trade-list snapshot for the scope identified by meta.tradeScope, along with cancellation details.
    pub data: WsBroadcastTradeCancelConfirmedUserTradesUpdateEventData,
    /// Always `USER_TRADES_UPDATE`, identifying this frame as a user trade-list update.
    pub event: WsBroadcastTradeCancelConfirmedUserTradesUpdateEventEvent,
    /// Metadata identifying the TRADE_CANCEL_CONFIRMED update, the affected and removed trade IDs, the emission time, and whether the snapshot represents active or completed trades.
    pub meta: WsBroadcastTradeCancelConfirmedUserTradesUpdateEventMeta,
    /// Authenticated user-trades topic in the form `trades:{userId}`, where `{userId}` is the subscribed user’s identifier.
    pub topic: String,
}

impl WsBroadcastTradeCancelConfirmedUserTradesUpdateEvent {
    pub fn builder() -> WsBroadcastTradeCancelConfirmedUserTradesUpdateEventBuilder {
        <WsBroadcastTradeCancelConfirmedUserTradesUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeCancelConfirmedUserTradesUpdateEventBuilder {
    data: Option<WsBroadcastTradeCancelConfirmedUserTradesUpdateEventData>,
    event: Option<WsBroadcastTradeCancelConfirmedUserTradesUpdateEventEvent>,
    meta: Option<WsBroadcastTradeCancelConfirmedUserTradesUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeCancelConfirmedUserTradesUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeCancelConfirmedUserTradesUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(
        mut self,
        value: WsBroadcastTradeCancelConfirmedUserTradesUpdateEventEvent,
    ) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeCancelConfirmedUserTradesUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeCancelConfirmedUserTradesUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeCancelConfirmedUserTradesUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeCancelConfirmedUserTradesUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeCancelConfirmedUserTradesUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeCancelConfirmedUserTradesUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeCancelConfirmedUserTradesUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeCancelConfirmedUserTradesUpdateEvent {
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
