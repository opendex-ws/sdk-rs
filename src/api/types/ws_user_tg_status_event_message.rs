pub use crate::prelude::*;

/// WebSocket message carrying `USER_TG_STATUS` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsUserTgStatusEventMessage {
    pub data: TgLoginStatusResponse,
    /// Event type. Always `USER_TG_STATUS`.
    pub event: WsUserTgStatusEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Authenticated user topic emitted as `user:{userId}`.
    pub topic: String,
}

impl WsUserTgStatusEventMessage {
    pub fn builder() -> WsUserTgStatusEventMessageBuilder {
        <WsUserTgStatusEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsUserTgStatusEventMessageBuilder {
    data: Option<TgLoginStatusResponse>,
    event: Option<WsUserTgStatusEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsUserTgStatusEventMessageBuilder {
    pub fn data(mut self, value: TgLoginStatusResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsUserTgStatusEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsUserTgStatusEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsUserTgStatusEventMessageBuilder::data)
    /// - [`event`](WsUserTgStatusEventMessageBuilder::event)
    /// - [`meta`](WsUserTgStatusEventMessageBuilder::meta)
    /// - [`topic`](WsUserTgStatusEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsUserTgStatusEventMessage, BuildError> {
        Ok(WsUserTgStatusEventMessage {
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
