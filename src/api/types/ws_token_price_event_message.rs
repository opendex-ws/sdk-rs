pub use crate::prelude::*;

/// WebSocket message carrying `TOKEN_PRICE` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTokenPriceEventMessage {
    pub data: TokenMarketLiveSnapshot,
    /// Event type. Always `TOKEN_PRICE`.
    pub event: WsTokenPriceEventMessageEvent,
    pub meta: TokenTopicMeta,
    /// Token price topic emitted as `token:{chain}:{address}:price`.
    pub topic: String,
}

impl WsTokenPriceEventMessage {
    pub fn builder() -> WsTokenPriceEventMessageBuilder {
        <WsTokenPriceEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTokenPriceEventMessageBuilder {
    data: Option<TokenMarketLiveSnapshot>,
    event: Option<WsTokenPriceEventMessageEvent>,
    meta: Option<TokenTopicMeta>,
    topic: Option<String>,
}

impl WsTokenPriceEventMessageBuilder {
    pub fn data(mut self, value: TokenMarketLiveSnapshot) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsTokenPriceEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsTokenPriceEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsTokenPriceEventMessageBuilder::data)
    /// - [`event`](WsTokenPriceEventMessageBuilder::event)
    /// - [`meta`](WsTokenPriceEventMessageBuilder::meta)
    /// - [`topic`](WsTokenPriceEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsTokenPriceEventMessage, BuildError> {
        Ok(WsTokenPriceEventMessage {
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
