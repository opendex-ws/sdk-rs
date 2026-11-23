pub use crate::prelude::*;

/// WebSocket frame notifying an authenticated user that a trade update failed.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEvent {
    /// Error payload for a failed user trade update. Its detail contains the error message and may identify related swaps and the trade side.
    pub data: UserTradeUpdateErrorData,
    /// Event type. Always `USER_TRADE_UPDATE_ERROR`.
    pub event: WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventEvent,
    /// Metadata for this failed trade-update broadcast, including the TRADE_UPDATE_ERROR lifecycle, related trade IDs, any removed trade IDs, and the emission time.
    pub meta: WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventMeta,
    /// Authenticated user's WebSocket topic, formatted as `user:{userId}`, where `userId` is a UUID.
    pub topic: String,
}

impl WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEvent {
    pub fn builder() -> WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventBuilder {
        <WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventBuilder {
    data: Option<UserTradeUpdateErrorData>,
    event: Option<WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventEvent>,
    meta: Option<WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventBuilder {
    pub fn data(mut self, value: UserTradeUpdateErrorData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(
        mut self,
        value: WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventEvent,
    ) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventBuilder::data)
    /// - [`event`](WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEvent, BuildError> {
        Ok(WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEvent {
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
