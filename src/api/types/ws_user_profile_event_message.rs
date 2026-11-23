pub use crate::prelude::*;

/// WebSocket message carrying `USER_PROFILE` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsUserProfileEventMessage {
    pub data: ProfileResponse,
    /// Event type. Always `USER_PROFILE`.
    pub event: WsUserProfileEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Authenticated user topic emitted as `user:{userId}`.
    pub topic: String,
}

impl WsUserProfileEventMessage {
    pub fn builder() -> WsUserProfileEventMessageBuilder {
        <WsUserProfileEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsUserProfileEventMessageBuilder {
    data: Option<ProfileResponse>,
    event: Option<WsUserProfileEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsUserProfileEventMessageBuilder {
    pub fn data(mut self, value: ProfileResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsUserProfileEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsUserProfileEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsUserProfileEventMessageBuilder::data)
    /// - [`event`](WsUserProfileEventMessageBuilder::event)
    /// - [`meta`](WsUserProfileEventMessageBuilder::meta)
    /// - [`topic`](WsUserProfileEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsUserProfileEventMessage, BuildError> {
        Ok(WsUserProfileEventMessage {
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
