pub use crate::prelude::*;

/// WebSocket message carrying `REFERRAL_CODE` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsReferralCodeEventMessage {
    pub data: ReferralCodeResponse,
    /// Event type. Always `REFERRAL_CODE`.
    pub event: WsReferralCodeEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Authenticated user topic emitted as `user:{userId}`.
    pub topic: String,
}

impl WsReferralCodeEventMessage {
    pub fn builder() -> WsReferralCodeEventMessageBuilder {
        <WsReferralCodeEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsReferralCodeEventMessageBuilder {
    data: Option<ReferralCodeResponse>,
    event: Option<WsReferralCodeEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsReferralCodeEventMessageBuilder {
    pub fn data(mut self, value: ReferralCodeResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsReferralCodeEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsReferralCodeEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsReferralCodeEventMessageBuilder::data)
    /// - [`event`](WsReferralCodeEventMessageBuilder::event)
    /// - [`meta`](WsReferralCodeEventMessageBuilder::meta)
    /// - [`topic`](WsReferralCodeEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsReferralCodeEventMessage, BuildError> {
        Ok(WsReferralCodeEventMessage {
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
