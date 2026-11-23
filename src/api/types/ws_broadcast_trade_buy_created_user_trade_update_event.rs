pub use crate::prelude::*;

/// Asynchronously broadcast to an authenticated v2 WebSocket user topic when a BUY trade is created. The frame contains the affected trade, operation details, and identifiers of trades refreshed or removed from the user's trade view.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeBuyCreatedUserTradeUpdateEvent {
    /// Payload for a `BUY_CREATED` user trade update, containing the affected active or completed trade and the details of the BUY operation that created it.
    pub data: WsBroadcastTradeBuyCreatedUserTradeUpdateEventData,
    /// Identifies this frame as a user trade update.
    pub event: WsBroadcastTradeBuyCreatedUserTradeUpdateEventEvent,
    /// Metadata for this authenticated user WebSocket frame, identifying the `BUY_CREATED` update, when it was emitted, and which trade IDs were refreshed or removed from the user's trade view.
    pub meta: WsBroadcastTradeBuyCreatedUserTradeUpdateEventMeta,
    /// Authenticated user topic receiving the frame, formatted as `user:{userId}`, where `userId` is a UUID.
    pub topic: String,
}

impl WsBroadcastTradeBuyCreatedUserTradeUpdateEvent {
    pub fn builder() -> WsBroadcastTradeBuyCreatedUserTradeUpdateEventBuilder {
        <WsBroadcastTradeBuyCreatedUserTradeUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeBuyCreatedUserTradeUpdateEventBuilder {
    data: Option<WsBroadcastTradeBuyCreatedUserTradeUpdateEventData>,
    event: Option<WsBroadcastTradeBuyCreatedUserTradeUpdateEventEvent>,
    meta: Option<WsBroadcastTradeBuyCreatedUserTradeUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeBuyCreatedUserTradeUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeBuyCreatedUserTradeUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTradeBuyCreatedUserTradeUpdateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeBuyCreatedUserTradeUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeBuyCreatedUserTradeUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeBuyCreatedUserTradeUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeBuyCreatedUserTradeUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeBuyCreatedUserTradeUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeBuyCreatedUserTradeUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeBuyCreatedUserTradeUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeBuyCreatedUserTradeUpdateEvent {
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
