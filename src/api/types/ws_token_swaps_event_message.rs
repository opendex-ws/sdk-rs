pub use crate::prelude::*;

/// WebSocket message carrying `TOKEN_SWAPS` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTokenSwapsEventMessage {
    pub data: Vec<TokenSwap>,
    /// Event type. Always `TOKEN_SWAPS`.
    pub event: WsTokenSwapsEventMessageEvent,
    pub meta: TokenTopicMeta,
    /// Token swaps topic emitted as `token:{chain}:{address}:swaps`.
    pub topic: String,
}

impl WsTokenSwapsEventMessage {
    pub fn builder() -> WsTokenSwapsEventMessageBuilder {
        <WsTokenSwapsEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTokenSwapsEventMessageBuilder {
    data: Option<Vec<TokenSwap>>,
    event: Option<WsTokenSwapsEventMessageEvent>,
    meta: Option<TokenTopicMeta>,
    topic: Option<String>,
}

impl WsTokenSwapsEventMessageBuilder {
    pub fn data(mut self, value: Vec<TokenSwap>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsTokenSwapsEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: TokenTopicMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsTokenSwapsEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsTokenSwapsEventMessageBuilder::data)
    /// - [`event`](WsTokenSwapsEventMessageBuilder::event)
    /// - [`meta`](WsTokenSwapsEventMessageBuilder::meta)
    /// - [`topic`](WsTokenSwapsEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsTokenSwapsEventMessage, BuildError> {
        Ok(WsTokenSwapsEventMessage {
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
