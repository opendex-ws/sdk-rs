pub use crate::prelude::*;

/// Authenticated asynchronous WebSocket broadcast on the user's `user:{userId}` topic when a sell swap is submitted. Submission does not indicate on-chain confirmation or finality.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeSellSubmittedUserTradeUpdateEvent {
    /// Payload containing the trade affected by the submitted swap and the swap submission details.
    pub data: WsBroadcastTradeSellSubmittedUserTradeUpdateEventData,
    /// Top-level event name for this user trade update: always `USER_TRADE_UPDATE`.
    pub event: WsBroadcastTradeSellSubmittedUserTradeUpdateEventEvent,
    /// Metadata identifying the `SELL_SUBMITTED` lifecycle update, the trade IDs refreshed by the update, the trade IDs removed from the represented view, and when the frame was emitted.
    pub meta: WsBroadcastTradeSellSubmittedUserTradeUpdateEventMeta,
    /// Authenticated user topic for this broadcast, formatted as `user:{userId}`.
    pub topic: String,
}

impl WsBroadcastTradeSellSubmittedUserTradeUpdateEvent {
    pub fn builder() -> WsBroadcastTradeSellSubmittedUserTradeUpdateEventBuilder {
        <WsBroadcastTradeSellSubmittedUserTradeUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSellSubmittedUserTradeUpdateEventBuilder {
    data: Option<WsBroadcastTradeSellSubmittedUserTradeUpdateEventData>,
    event: Option<WsBroadcastTradeSellSubmittedUserTradeUpdateEventEvent>,
    meta: Option<WsBroadcastTradeSellSubmittedUserTradeUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeSellSubmittedUserTradeUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeSellSubmittedUserTradeUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTradeSellSubmittedUserTradeUpdateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeSellSubmittedUserTradeUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSellSubmittedUserTradeUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeSellSubmittedUserTradeUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeSellSubmittedUserTradeUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeSellSubmittedUserTradeUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeSellSubmittedUserTradeUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeSellSubmittedUserTradeUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeSellSubmittedUserTradeUpdateEvent {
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
