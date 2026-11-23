pub use crate::prelude::*;

/// WebSocket frame notifying an authenticated user that a buy swap was submitted, with the updated trade, submission details, and list-scope changes.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeBuySubmittedUserTradeUpdateEvent {
    /// Payload for a `BUY_SUBMITTED` user trade update, containing one trade snapshot and the submitted swap details.
    pub data: WsBroadcastTradeBuySubmittedUserTradeUpdateEventData,
    /// Event type. Always `USER_TRADE_UPDATE`.
    pub event: WsBroadcastTradeBuySubmittedUserTradeUpdateEventEvent,
    /// Metadata for a `BUY_SUBMITTED` update, including the IDs of hydrated active or completed trades in the update set, IDs removed from the user’s trade set, and the time the frame was emitted.
    pub meta: WsBroadcastTradeBuySubmittedUserTradeUpdateEventMeta,
    /// Authenticated user topic receiving this frame, formatted as `user:{userId}`, where `userId` is a UUID.
    pub topic: String,
}

impl WsBroadcastTradeBuySubmittedUserTradeUpdateEvent {
    pub fn builder() -> WsBroadcastTradeBuySubmittedUserTradeUpdateEventBuilder {
        <WsBroadcastTradeBuySubmittedUserTradeUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeBuySubmittedUserTradeUpdateEventBuilder {
    data: Option<WsBroadcastTradeBuySubmittedUserTradeUpdateEventData>,
    event: Option<WsBroadcastTradeBuySubmittedUserTradeUpdateEventEvent>,
    meta: Option<WsBroadcastTradeBuySubmittedUserTradeUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeBuySubmittedUserTradeUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeBuySubmittedUserTradeUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTradeBuySubmittedUserTradeUpdateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeBuySubmittedUserTradeUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeBuySubmittedUserTradeUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeBuySubmittedUserTradeUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeBuySubmittedUserTradeUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeBuySubmittedUserTradeUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeBuySubmittedUserTradeUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeBuySubmittedUserTradeUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeBuySubmittedUserTradeUpdateEvent {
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
