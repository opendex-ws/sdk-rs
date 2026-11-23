pub use crate::prelude::*;

/// User-specific WebSocket frame reporting a `BUY_CREATED` change to one active or completed trade-list scope.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeBuyCreatedUserTradesUpdateEvent {
    /// Payload for the `BUY_CREATED` update. `trades` contains the current records in the affected active or completed list scope, and `detail` identifies the buy operation that caused the update.
    pub data: WsBroadcastTradeBuyCreatedUserTradesUpdateEventData,
    /// Event discriminator for this user-trades list update.
    pub event: WsBroadcastTradeBuyCreatedUserTradesUpdateEventEvent,
    /// Metadata identifying the affected trade-list scope, refreshed and removed trade IDs, the `BUY_CREATED` update type, and when the frame was emitted.
    pub meta: WsBroadcastTradeBuyCreatedUserTradesUpdateEventMeta,
    /// Authenticated user's trades topic, formatted as `trades:{userId}`, where `userId` is the user's UUID.
    pub topic: String,
}

impl WsBroadcastTradeBuyCreatedUserTradesUpdateEvent {
    pub fn builder() -> WsBroadcastTradeBuyCreatedUserTradesUpdateEventBuilder {
        <WsBroadcastTradeBuyCreatedUserTradesUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeBuyCreatedUserTradesUpdateEventBuilder {
    data: Option<WsBroadcastTradeBuyCreatedUserTradesUpdateEventData>,
    event: Option<WsBroadcastTradeBuyCreatedUserTradesUpdateEventEvent>,
    meta: Option<WsBroadcastTradeBuyCreatedUserTradesUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeBuyCreatedUserTradesUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeBuyCreatedUserTradesUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTradeBuyCreatedUserTradesUpdateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeBuyCreatedUserTradesUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeBuyCreatedUserTradesUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeBuyCreatedUserTradesUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeBuyCreatedUserTradesUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeBuyCreatedUserTradesUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeBuyCreatedUserTradesUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeBuyCreatedUserTradesUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeBuyCreatedUserTradesUpdateEvent {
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
