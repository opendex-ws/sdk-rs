pub use crate::prelude::*;

/// WebSocket frame notifying the authenticated user that a buy swap was submitted and providing refreshed trade-list data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeBuySubmittedUserTradesUpdateEvent {
    /// Payload with refreshed trade rows and details of the submitted buy swap for one `ACTIVE` or `COMPLETED` trade-list scope.
    pub data: WsBroadcastTradeBuySubmittedUserTradesUpdateEventData,
    /// Always `USER_TRADES_UPDATE` for this broadcast frame, identifying a scoped user trade-list refresh.
    pub event: WsBroadcastTradeBuySubmittedUserTradesUpdateEventEvent,
    /// Metadata identifying the `BUY_SUBMITTED` update, its emission time, refreshed and removed trade IDs, and the affected `ACTIVE` or `COMPLETED` list scope.
    pub meta: WsBroadcastTradeBuySubmittedUserTradesUpdateEventMeta,
    /// Authenticated user-trades topic in the form `trades:{userId}`, where `userId` is the user's UUID.
    pub topic: String,
}

impl WsBroadcastTradeBuySubmittedUserTradesUpdateEvent {
    pub fn builder() -> WsBroadcastTradeBuySubmittedUserTradesUpdateEventBuilder {
        <WsBroadcastTradeBuySubmittedUserTradesUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeBuySubmittedUserTradesUpdateEventBuilder {
    data: Option<WsBroadcastTradeBuySubmittedUserTradesUpdateEventData>,
    event: Option<WsBroadcastTradeBuySubmittedUserTradesUpdateEventEvent>,
    meta: Option<WsBroadcastTradeBuySubmittedUserTradesUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeBuySubmittedUserTradesUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeBuySubmittedUserTradesUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTradeBuySubmittedUserTradesUpdateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeBuySubmittedUserTradesUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeBuySubmittedUserTradesUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeBuySubmittedUserTradesUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeBuySubmittedUserTradesUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeBuySubmittedUserTradesUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeBuySubmittedUserTradesUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeBuySubmittedUserTradesUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeBuySubmittedUserTradesUpdateEvent {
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
