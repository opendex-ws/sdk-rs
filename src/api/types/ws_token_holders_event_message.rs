pub use crate::prelude::*;

/// WebSocket message carrying `TOKEN_HOLDERS` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTokenHoldersEventMessage {
    pub data: TokenHoldersResponse,
    /// Event type. Always `TOKEN_HOLDERS`.
    pub event: WsTokenHoldersEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Token holders topic emitted as `token:{chain}:{address}:holders`.
    pub topic: String,
}

impl WsTokenHoldersEventMessage {
    pub fn builder() -> WsTokenHoldersEventMessageBuilder {
        <WsTokenHoldersEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTokenHoldersEventMessageBuilder {
    data: Option<TokenHoldersResponse>,
    event: Option<WsTokenHoldersEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsTokenHoldersEventMessageBuilder {
    pub fn data(mut self, value: TokenHoldersResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsTokenHoldersEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsTokenHoldersEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsTokenHoldersEventMessageBuilder::data)
    /// - [`event`](WsTokenHoldersEventMessageBuilder::event)
    /// - [`meta`](WsTokenHoldersEventMessageBuilder::meta)
    /// - [`topic`](WsTokenHoldersEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsTokenHoldersEventMessage, BuildError> {
        Ok(WsTokenHoldersEventMessage {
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
