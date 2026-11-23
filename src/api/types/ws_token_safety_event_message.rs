pub use crate::prelude::*;

/// WebSocket message carrying `TOKEN_SAFETY` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTokenSafetyEventMessage {
    pub data: TokenSafetyResponse,
    /// Event type. Always `TOKEN_SAFETY`.
    pub event: WsTokenSafetyEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Token full-state page leaf topic.
    pub topic: String,
}

impl WsTokenSafetyEventMessage {
    pub fn builder() -> WsTokenSafetyEventMessageBuilder {
        <WsTokenSafetyEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTokenSafetyEventMessageBuilder {
    data: Option<TokenSafetyResponse>,
    event: Option<WsTokenSafetyEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsTokenSafetyEventMessageBuilder {
    pub fn data(mut self, value: TokenSafetyResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsTokenSafetyEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsTokenSafetyEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsTokenSafetyEventMessageBuilder::data)
    /// - [`event`](WsTokenSafetyEventMessageBuilder::event)
    /// - [`meta`](WsTokenSafetyEventMessageBuilder::meta)
    /// - [`topic`](WsTokenSafetyEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsTokenSafetyEventMessage, BuildError> {
        Ok(WsTokenSafetyEventMessage {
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
