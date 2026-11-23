pub use crate::prelude::*;

/// WebSocket message carrying `USER_PNL` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsUserPnlEventMessage {
    pub data: UserPnlResponse,
    /// Event type. Always `USER_PNL`.
    pub event: WsUserPnlEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Private live user P&L snapshot.
    pub topic: WsUserPnlEventMessageTopic,
}

impl WsUserPnlEventMessage {
    pub fn builder() -> WsUserPnlEventMessageBuilder {
        <WsUserPnlEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsUserPnlEventMessageBuilder {
    data: Option<UserPnlResponse>,
    event: Option<WsUserPnlEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<WsUserPnlEventMessageTopic>,
}

impl WsUserPnlEventMessageBuilder {
    pub fn data(mut self, value: UserPnlResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsUserPnlEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: LivecursorWindowMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: WsUserPnlEventMessageTopic) -> Self {
        self.topic = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsUserPnlEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsUserPnlEventMessageBuilder::data)
    /// - [`event`](WsUserPnlEventMessageBuilder::event)
    /// - [`meta`](WsUserPnlEventMessageBuilder::meta)
    /// - [`topic`](WsUserPnlEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsUserPnlEventMessage, BuildError> {
        Ok(WsUserPnlEventMessage {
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
