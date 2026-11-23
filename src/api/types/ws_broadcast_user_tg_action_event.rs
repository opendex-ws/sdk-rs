pub use crate::prelude::*;

/// Asynchronous `USER_TG_ACTION` WebSocket frame sent to the authenticated user's topic when a recognized Telegram chat action occurs.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastUserTgActionEvent {
    /// Selected Telegram chat-action payload exposed directly in `data`; use `meta.action` to determine whether it contains joined-chat, left-chat, or chat-title-edited fields.
    pub data: WsTgAction,
    /// Constant event name: `USER_TG_ACTION`.
    pub event: WsBroadcastUserTgActionEventEvent,
    /// Metadata identifying the Telegram action kind associated with this WebSocket frame.
    pub meta: TgActionMeta,
    /// Authenticated user topic receiving this broadcast, formatted as `user:{userId}`, where `userId` is a UUID.
    pub topic: String,
}

impl WsBroadcastUserTgActionEvent {
    pub fn builder() -> WsBroadcastUserTgActionEventBuilder {
        <WsBroadcastUserTgActionEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastUserTgActionEventBuilder {
    data: Option<WsTgAction>,
    event: Option<WsBroadcastUserTgActionEventEvent>,
    meta: Option<TgActionMeta>,
    topic: Option<String>,
}

impl WsBroadcastUserTgActionEventBuilder {
    pub fn data(mut self, value: WsTgAction) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastUserTgActionEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastUserTgActionEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastUserTgActionEventBuilder::data)
    /// - [`event`](WsBroadcastUserTgActionEventBuilder::event)
    /// - [`meta`](WsBroadcastUserTgActionEventBuilder::meta)
    /// - [`topic`](WsBroadcastUserTgActionEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastUserTgActionEvent, BuildError> {
        Ok(WsBroadcastUserTgActionEvent {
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
