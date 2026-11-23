pub use crate::prelude::*;

/// WebSocket message carrying `USER_TRADES` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsUserTradesEventMessage {
    pub data: UserTradesLivecursorResponse,
    /// Event type. Always `USER_TRADES`.
    pub event: WsUserTradesEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Authenticated user trade status page topic.
    pub topic: String,
}

impl WsUserTradesEventMessage {
    pub fn builder() -> WsUserTradesEventMessageBuilder {
        <WsUserTradesEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsUserTradesEventMessageBuilder {
    data: Option<UserTradesLivecursorResponse>,
    event: Option<WsUserTradesEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsUserTradesEventMessageBuilder {
    pub fn data(mut self, value: UserTradesLivecursorResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsUserTradesEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: LivecursorWindowMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsUserTradesEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsUserTradesEventMessageBuilder::data)
    /// - [`event`](WsUserTradesEventMessageBuilder::event)
    /// - [`meta`](WsUserTradesEventMessageBuilder::meta)
    /// - [`topic`](WsUserTradesEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsUserTradesEventMessage, BuildError> {
        Ok(WsUserTradesEventMessage {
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
