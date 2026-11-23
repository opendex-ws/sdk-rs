pub use crate::prelude::*;

/// WebSocket message carrying `TOKEN_TOP_TRADERS` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTokenTopTradersEventMessage {
    pub data: TokenTopTradersSnapshot,
    /// Event type. Always `TOKEN_TOP_TRADERS`.
    pub event: WsTokenTopTradersEventMessageEvent,
    pub meta: TokenTopicMeta,
    /// Token top-traders topic emitted as `token:{chain}:{address}:top_traders`.
    pub topic: String,
}

impl WsTokenTopTradersEventMessage {
    pub fn builder() -> WsTokenTopTradersEventMessageBuilder {
        <WsTokenTopTradersEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTokenTopTradersEventMessageBuilder {
    data: Option<TokenTopTradersSnapshot>,
    event: Option<WsTokenTopTradersEventMessageEvent>,
    meta: Option<TokenTopicMeta>,
    topic: Option<String>,
}

impl WsTokenTopTradersEventMessageBuilder {
    pub fn data(mut self, value: TokenTopTradersSnapshot) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsTokenTopTradersEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsTokenTopTradersEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsTokenTopTradersEventMessageBuilder::data)
    /// - [`event`](WsTokenTopTradersEventMessageBuilder::event)
    /// - [`meta`](WsTokenTopTradersEventMessageBuilder::meta)
    /// - [`topic`](WsTokenTopTradersEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsTokenTopTradersEventMessage, BuildError> {
        Ok(WsTokenTopTradersEventMessage {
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
