pub use crate::prelude::*;

/// Broadcast frame for an authenticated user's refreshed trade-list state after a sell swap is submitted.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeSellSubmittedUserTradesUpdateEvent {
    /// Refreshed trade list and details for the submitted sell swap.
    pub data: WsBroadcastTradeSellSubmittedUserTradesUpdateEventData,
    /// Fixed event name: `USER_TRADES_UPDATE`.
    pub event: WsBroadcastTradeSellSubmittedUserTradesUpdateEventEvent,
    /// Metadata for this user trade-list refresh, including the `SELL_SUBMITTED` lifecycle update, refreshed and removed trade IDs, represented trade-list scope, and frame emission time.
    pub meta: WsBroadcastTradeSellSubmittedUserTradesUpdateEventMeta,
    /// Authenticated user's trades-update topic in the form `trades:{userId}`, where `userId` is a UUID.
    pub topic: String,
}

impl WsBroadcastTradeSellSubmittedUserTradesUpdateEvent {
    pub fn builder() -> WsBroadcastTradeSellSubmittedUserTradesUpdateEventBuilder {
        <WsBroadcastTradeSellSubmittedUserTradesUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSellSubmittedUserTradesUpdateEventBuilder {
    data: Option<WsBroadcastTradeSellSubmittedUserTradesUpdateEventData>,
    event: Option<WsBroadcastTradeSellSubmittedUserTradesUpdateEventEvent>,
    meta: Option<WsBroadcastTradeSellSubmittedUserTradesUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeSellSubmittedUserTradesUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeSellSubmittedUserTradesUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTradeSellSubmittedUserTradesUpdateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeSellSubmittedUserTradesUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSellSubmittedUserTradesUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeSellSubmittedUserTradesUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeSellSubmittedUserTradesUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeSellSubmittedUserTradesUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeSellSubmittedUserTradesUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeSellSubmittedUserTradesUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeSellSubmittedUserTradesUpdateEvent {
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
