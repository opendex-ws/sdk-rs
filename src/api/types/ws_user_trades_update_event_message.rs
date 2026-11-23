pub use crate::prelude::*;

/// WebSocket message carrying `USER_TRADES_UPDATE` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsUserTradesUpdateEventMessage {
    pub data: WsUserTradesUpdateEventMessageData,
    /// Event type. Always `USER_TRADES_UPDATE`.
    pub event: WsUserTradesUpdateEventMessageEvent,
    pub meta: WsUserTradesUpdateEventMessageMeta,
    /// Authenticated active/completed trade-list update topic.
    pub topic: String,
}

impl WsUserTradesUpdateEventMessage {
    pub fn builder() -> WsUserTradesUpdateEventMessageBuilder {
        <WsUserTradesUpdateEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsUserTradesUpdateEventMessageBuilder {
    data: Option<WsUserTradesUpdateEventMessageData>,
    event: Option<WsUserTradesUpdateEventMessageEvent>,
    meta: Option<WsUserTradesUpdateEventMessageMeta>,
    topic: Option<String>,
}

impl WsUserTradesUpdateEventMessageBuilder {
    pub fn data(mut self, value: WsUserTradesUpdateEventMessageData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsUserTradesUpdateEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsUserTradesUpdateEventMessageMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsUserTradesUpdateEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsUserTradesUpdateEventMessageBuilder::data)
    /// - [`event`](WsUserTradesUpdateEventMessageBuilder::event)
    /// - [`meta`](WsUserTradesUpdateEventMessageBuilder::meta)
    /// - [`topic`](WsUserTradesUpdateEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsUserTradesUpdateEventMessage, BuildError> {
        Ok(WsUserTradesUpdateEventMessage {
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
