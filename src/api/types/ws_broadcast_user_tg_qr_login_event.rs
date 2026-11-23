pub use crate::prelude::*;

/// Authenticated-user WebSocket frame reporting Telegram QR-login progress. The fixed `event` value is `USER_TG_QR_LOGIN`; use `meta.qrStatus` to interpret the `data` payload.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastUserTgQrLoginEvent {
    /// Telegram QR-login progress payload. Use `meta.qrStatus`, not a field inside this object, to distinguish a new QR code, successful login, required password, invalid password, or error.
    pub data: QrLoginEventSerde,
    /// Identifies this frame as a Telegram QR-login update.
    pub event: WsBroadcastUserTgQrLoginEventEvent,
    /// Metadata containing the current Telegram QR-login status in `qrStatus`.
    pub meta: QrLoginMeta,
    /// Authenticated user topic for this frame, formatted as `user:{userId}`, where `userId` is a UUID.
    pub topic: String,
}

impl WsBroadcastUserTgQrLoginEvent {
    pub fn builder() -> WsBroadcastUserTgQrLoginEventBuilder {
        <WsBroadcastUserTgQrLoginEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastUserTgQrLoginEventBuilder {
    data: Option<QrLoginEventSerde>,
    event: Option<WsBroadcastUserTgQrLoginEventEvent>,
    meta: Option<QrLoginMeta>,
    topic: Option<String>,
}

impl WsBroadcastUserTgQrLoginEventBuilder {
    pub fn data(mut self, value: QrLoginEventSerde) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastUserTgQrLoginEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastUserTgQrLoginEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastUserTgQrLoginEventBuilder::data)
    /// - [`event`](WsBroadcastUserTgQrLoginEventBuilder::event)
    /// - [`meta`](WsBroadcastUserTgQrLoginEventBuilder::meta)
    /// - [`topic`](WsBroadcastUserTgQrLoginEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastUserTgQrLoginEvent, BuildError> {
        Ok(WsBroadcastUserTgQrLoginEvent {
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
