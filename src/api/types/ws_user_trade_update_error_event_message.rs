pub use crate::prelude::*;

/// WebSocket message carrying `USER_TRADE_UPDATE_ERROR` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsUserTradeUpdateErrorEventMessage {
    pub data: UserTradeUpdateErrorData,
    /// Event type. Always `USER_TRADE_UPDATE_ERROR`.
    pub event: WsUserTradeUpdateErrorEventMessageEvent,
    pub meta: WsUserTradeUpdateErrorEventMessageMeta,
    /// Authenticated user topic emitted as `user:{userId}`.
    pub topic: String,
}

impl WsUserTradeUpdateErrorEventMessage {
    pub fn builder() -> WsUserTradeUpdateErrorEventMessageBuilder {
        <WsUserTradeUpdateErrorEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsUserTradeUpdateErrorEventMessageBuilder {
    data: Option<UserTradeUpdateErrorData>,
    event: Option<WsUserTradeUpdateErrorEventMessageEvent>,
    meta: Option<WsUserTradeUpdateErrorEventMessageMeta>,
    topic: Option<String>,
}

impl WsUserTradeUpdateErrorEventMessageBuilder {
    pub fn data(mut self, value: UserTradeUpdateErrorData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsUserTradeUpdateErrorEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsUserTradeUpdateErrorEventMessageMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsUserTradeUpdateErrorEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsUserTradeUpdateErrorEventMessageBuilder::data)
    /// - [`event`](WsUserTradeUpdateErrorEventMessageBuilder::event)
    /// - [`meta`](WsUserTradeUpdateErrorEventMessageBuilder::meta)
    /// - [`topic`](WsUserTradeUpdateErrorEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsUserTradeUpdateErrorEventMessage, BuildError> {
        Ok(WsUserTradeUpdateErrorEventMessage {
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
