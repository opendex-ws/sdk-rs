pub use crate::prelude::*;

/// WebSocket message carrying `USER_TG_QR_LOGIN` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsUserTgQrLoginEventMessage {
    pub data: QrLoginEventSerde,
    /// Event type. Always `USER_TG_QR_LOGIN`.
    pub event: WsUserTgQrLoginEventMessageEvent,
    pub meta: QrLoginMeta,
    /// Authenticated user topic emitted as `user:{userId}`.
    pub topic: String,
}

impl WsUserTgQrLoginEventMessage {
    pub fn builder() -> WsUserTgQrLoginEventMessageBuilder {
        <WsUserTgQrLoginEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsUserTgQrLoginEventMessageBuilder {
    data: Option<QrLoginEventSerde>,
    event: Option<WsUserTgQrLoginEventMessageEvent>,
    meta: Option<QrLoginMeta>,
    topic: Option<String>,
}

impl WsUserTgQrLoginEventMessageBuilder {
    pub fn data(mut self, value: QrLoginEventSerde) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsUserTgQrLoginEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: QrLoginMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsUserTgQrLoginEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsUserTgQrLoginEventMessageBuilder::data)
    /// - [`event`](WsUserTgQrLoginEventMessageBuilder::event)
    /// - [`meta`](WsUserTgQrLoginEventMessageBuilder::meta)
    /// - [`topic`](WsUserTgQrLoginEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsUserTgQrLoginEventMessage, BuildError> {
        Ok(WsUserTgQrLoginEventMessage {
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
