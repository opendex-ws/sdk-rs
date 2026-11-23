pub use crate::prelude::*;

/// Authenticated-user WebSocket frame emitted when a trade swap is confirmed. It identifies the user topic and event and includes the affected trade, swap-confirmation details, update metadata, and emission timestamp.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeSwapConfirmedUserTradeUpdateEvent {
    /// Payload containing the trade affected by the confirmed swap and the swap confirmation details.
    pub data: WsBroadcastTradeSwapConfirmedUserTradeUpdateEventData,
    /// Fixed event name for this frame: USER_TRADE_UPDATE.
    pub event: WsBroadcastTradeSwapConfirmedUserTradeUpdateEventEvent,
    /// Metadata for this user's `SWAP_CONFIRMED` trade update, including the lifecycle marker, trade IDs to refresh or remove, and the server emission timestamp.
    pub meta: WsBroadcastTradeSwapConfirmedUserTradeUpdateEventMeta,
    /// Authenticated user's WebSocket topic in the form user:{userId}, where `userId` is a UUID.
    pub topic: String,
}

impl WsBroadcastTradeSwapConfirmedUserTradeUpdateEvent {
    pub fn builder() -> WsBroadcastTradeSwapConfirmedUserTradeUpdateEventBuilder {
        <WsBroadcastTradeSwapConfirmedUserTradeUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSwapConfirmedUserTradeUpdateEventBuilder {
    data: Option<WsBroadcastTradeSwapConfirmedUserTradeUpdateEventData>,
    event: Option<WsBroadcastTradeSwapConfirmedUserTradeUpdateEventEvent>,
    meta: Option<WsBroadcastTradeSwapConfirmedUserTradeUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeSwapConfirmedUserTradeUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeSwapConfirmedUserTradeUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTradeSwapConfirmedUserTradeUpdateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeSwapConfirmedUserTradeUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSwapConfirmedUserTradeUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeSwapConfirmedUserTradeUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeSwapConfirmedUserTradeUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeSwapConfirmedUserTradeUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeSwapConfirmedUserTradeUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeSwapConfirmedUserTradeUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeSwapConfirmedUserTradeUpdateEvent {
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
