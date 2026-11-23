pub use crate::prelude::*;

/// WebSocket message carrying `TOKEN_HOLDERS_CHANGE` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTokenHoldersChangeEventMessage {
    pub data: TokenHolderDistributionUpdate,
    /// Event type. Always `TOKEN_HOLDERS_CHANGE`.
    pub event: WsTokenHoldersChangeEventMessageEvent,
    pub meta: TokenTopicMeta,
    /// Token holders topic emitted as `token:{chain}:{address}:holders`.
    pub topic: String,
}

impl WsTokenHoldersChangeEventMessage {
    pub fn builder() -> WsTokenHoldersChangeEventMessageBuilder {
        <WsTokenHoldersChangeEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTokenHoldersChangeEventMessageBuilder {
    data: Option<TokenHolderDistributionUpdate>,
    event: Option<WsTokenHoldersChangeEventMessageEvent>,
    meta: Option<TokenTopicMeta>,
    topic: Option<String>,
}

impl WsTokenHoldersChangeEventMessageBuilder {
    pub fn data(mut self, value: TokenHolderDistributionUpdate) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsTokenHoldersChangeEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsTokenHoldersChangeEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsTokenHoldersChangeEventMessageBuilder::data)
    /// - [`event`](WsTokenHoldersChangeEventMessageBuilder::event)
    /// - [`meta`](WsTokenHoldersChangeEventMessageBuilder::meta)
    /// - [`topic`](WsTokenHoldersChangeEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsTokenHoldersChangeEventMessage, BuildError> {
        Ok(WsTokenHoldersChangeEventMessage {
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
