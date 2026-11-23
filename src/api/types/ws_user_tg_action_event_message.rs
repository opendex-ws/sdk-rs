pub use crate::prelude::*;

/// WebSocket message carrying `USER_TG_ACTION` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsUserTgActionEventMessage {
    pub data: WsTgAction,
    /// Event type. Always `USER_TG_ACTION`.
    pub event: WsUserTgActionEventMessageEvent,
    pub meta: TgActionMeta,
    /// Authenticated user topic emitted as `user:{userId}`.
    pub topic: String,
}

impl WsUserTgActionEventMessage {
    pub fn builder() -> WsUserTgActionEventMessageBuilder {
        <WsUserTgActionEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsUserTgActionEventMessageBuilder {
    data: Option<WsTgAction>,
    event: Option<WsUserTgActionEventMessageEvent>,
    meta: Option<TgActionMeta>,
    topic: Option<String>,
}

impl WsUserTgActionEventMessageBuilder {
    pub fn data(mut self, value: WsTgAction) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsUserTgActionEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: TgActionMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsUserTgActionEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsUserTgActionEventMessageBuilder::data)
    /// - [`event`](WsUserTgActionEventMessageBuilder::event)
    /// - [`meta`](WsUserTgActionEventMessageBuilder::meta)
    /// - [`topic`](WsUserTgActionEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsUserTgActionEventMessage, BuildError> {
        Ok(WsUserTgActionEventMessage {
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
