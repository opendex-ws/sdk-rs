pub use crate::prelude::*;

/// WebSocket message carrying `TOKEN_DEV_TOKENS` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTokenDevTokensEventMessage {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<DevTokensResponse>,
    /// Event type. Always `TOKEN_DEV_TOKENS`.
    pub event: WsTokenDevTokensEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Token full-state page leaf topic.
    pub topic: String,
}

impl WsTokenDevTokensEventMessage {
    pub fn builder() -> WsTokenDevTokensEventMessageBuilder {
        <WsTokenDevTokensEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTokenDevTokensEventMessageBuilder {
    data: Option<DevTokensResponse>,
    event: Option<WsTokenDevTokensEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsTokenDevTokensEventMessageBuilder {
    pub fn data(mut self, value: DevTokensResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsTokenDevTokensEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsTokenDevTokensEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`event`](WsTokenDevTokensEventMessageBuilder::event)
    /// - [`meta`](WsTokenDevTokensEventMessageBuilder::meta)
    /// - [`topic`](WsTokenDevTokensEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsTokenDevTokensEventMessage, BuildError> {
        Ok(WsTokenDevTokensEventMessage {
            data: self.data,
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
