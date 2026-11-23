pub use crate::prelude::*;

/// WebSocket message carrying `TOKEN_HOLDER_COUNT` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTokenHolderCountEventMessage {
    pub data: TokenHoldersSnapshot,
    /// Event type. Always `TOKEN_HOLDER_COUNT`.
    pub event: WsTokenHolderCountEventMessageEvent,
    pub meta: TokenTopicMeta,
    /// Token holders topic emitted as `token:{chain}:{address}:holders`.
    pub topic: String,
}

impl WsTokenHolderCountEventMessage {
    pub fn builder() -> WsTokenHolderCountEventMessageBuilder {
        <WsTokenHolderCountEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTokenHolderCountEventMessageBuilder {
    data: Option<TokenHoldersSnapshot>,
    event: Option<WsTokenHolderCountEventMessageEvent>,
    meta: Option<TokenTopicMeta>,
    topic: Option<String>,
}

impl WsTokenHolderCountEventMessageBuilder {
    pub fn data(mut self, value: TokenHoldersSnapshot) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsTokenHolderCountEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsTokenHolderCountEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsTokenHolderCountEventMessageBuilder::data)
    /// - [`event`](WsTokenHolderCountEventMessageBuilder::event)
    /// - [`meta`](WsTokenHolderCountEventMessageBuilder::meta)
    /// - [`topic`](WsTokenHolderCountEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsTokenHolderCountEventMessage, BuildError> {
        Ok(WsTokenHolderCountEventMessage {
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
