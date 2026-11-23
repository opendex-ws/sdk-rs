pub use crate::prelude::*;

/// WebSocket message carrying `TOKEN_HOLDER_BALANCES` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTokenHolderBalancesEventMessage {
    pub data: TokenHolderBalanceUpdate,
    /// Event type. Always `TOKEN_HOLDER_BALANCES`.
    pub event: WsTokenHolderBalancesEventMessageEvent,
    pub meta: TokenTopicMeta,
    /// Token holders topic emitted as `token:{chain}:{address}:holders`.
    pub topic: String,
}

impl WsTokenHolderBalancesEventMessage {
    pub fn builder() -> WsTokenHolderBalancesEventMessageBuilder {
        <WsTokenHolderBalancesEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTokenHolderBalancesEventMessageBuilder {
    data: Option<TokenHolderBalanceUpdate>,
    event: Option<WsTokenHolderBalancesEventMessageEvent>,
    meta: Option<TokenTopicMeta>,
    topic: Option<String>,
}

impl WsTokenHolderBalancesEventMessageBuilder {
    pub fn data(mut self, value: TokenHolderBalanceUpdate) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsTokenHolderBalancesEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsTokenHolderBalancesEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsTokenHolderBalancesEventMessageBuilder::data)
    /// - [`event`](WsTokenHolderBalancesEventMessageBuilder::event)
    /// - [`meta`](WsTokenHolderBalancesEventMessageBuilder::meta)
    /// - [`topic`](WsTokenHolderBalancesEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsTokenHolderBalancesEventMessage, BuildError> {
        Ok(WsTokenHolderBalancesEventMessage {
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
