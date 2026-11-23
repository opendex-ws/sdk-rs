pub use crate::prelude::*;

/// WebSocket message carrying `USER_SETTINGS` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsUserSettingsEventMessage {
    pub data: SettingsResponse,
    /// Event type. Always `USER_SETTINGS`.
    pub event: WsUserSettingsEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Authenticated user topic emitted as `user:{userId}`.
    pub topic: String,
}

impl WsUserSettingsEventMessage {
    pub fn builder() -> WsUserSettingsEventMessageBuilder {
        <WsUserSettingsEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsUserSettingsEventMessageBuilder {
    data: Option<SettingsResponse>,
    event: Option<WsUserSettingsEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsUserSettingsEventMessageBuilder {
    pub fn data(mut self, value: SettingsResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsUserSettingsEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsUserSettingsEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsUserSettingsEventMessageBuilder::data)
    /// - [`event`](WsUserSettingsEventMessageBuilder::event)
    /// - [`meta`](WsUserSettingsEventMessageBuilder::meta)
    /// - [`topic`](WsUserSettingsEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsUserSettingsEventMessage, BuildError> {
        Ok(WsUserSettingsEventMessage {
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
