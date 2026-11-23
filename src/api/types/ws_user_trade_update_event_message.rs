pub use crate::prelude::*;

/// WebSocket message carrying `USER_TRADE_UPDATE` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsUserTradeUpdateEventMessage {
    pub data: WsUserTradeUpdateEventMessageData,
    /// Event type. Always `USER_TRADE_UPDATE`.
    pub event: WsUserTradeUpdateEventMessageEvent,
    pub meta: WsUserTradeUpdateEventMessageMeta,
    /// Authenticated user topic emitted as `user:{userId}`.
    pub topic: String,
}

impl WsUserTradeUpdateEventMessage {
    pub fn builder() -> WsUserTradeUpdateEventMessageBuilder {
        <WsUserTradeUpdateEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsUserTradeUpdateEventMessageBuilder {
    data: Option<WsUserTradeUpdateEventMessageData>,
    event: Option<WsUserTradeUpdateEventMessageEvent>,
    meta: Option<WsUserTradeUpdateEventMessageMeta>,
    topic: Option<String>,
}

impl WsUserTradeUpdateEventMessageBuilder {
    pub fn data(mut self, value: WsUserTradeUpdateEventMessageData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsUserTradeUpdateEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsUserTradeUpdateEventMessageMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsUserTradeUpdateEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsUserTradeUpdateEventMessageBuilder::data)
    /// - [`event`](WsUserTradeUpdateEventMessageBuilder::event)
    /// - [`meta`](WsUserTradeUpdateEventMessageBuilder::meta)
    /// - [`topic`](WsUserTradeUpdateEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsUserTradeUpdateEventMessage, BuildError> {
        Ok(WsUserTradeUpdateEventMessage {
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
