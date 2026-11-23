pub use crate::prelude::*;

/// WebSocket message carrying `TOKEN_CANDLE` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTokenCandleEventMessage {
    pub data: TokenCandleUpdate,
    /// Event type. Always `TOKEN_CANDLE`.
    pub event: WsTokenCandleEventMessageEvent,
    pub meta: TokenCandleMeta,
    /// Token candle topic emitted as `token:{chain}:{address}:candle:{timeframe}:{mode}`.
    pub topic: String,
}

impl WsTokenCandleEventMessage {
    pub fn builder() -> WsTokenCandleEventMessageBuilder {
        <WsTokenCandleEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTokenCandleEventMessageBuilder {
    data: Option<TokenCandleUpdate>,
    event: Option<WsTokenCandleEventMessageEvent>,
    meta: Option<TokenCandleMeta>,
    topic: Option<String>,
}

impl WsTokenCandleEventMessageBuilder {
    pub fn data(mut self, value: TokenCandleUpdate) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsTokenCandleEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: TokenCandleMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsTokenCandleEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsTokenCandleEventMessageBuilder::data)
    /// - [`event`](WsTokenCandleEventMessageBuilder::event)
    /// - [`meta`](WsTokenCandleEventMessageBuilder::meta)
    /// - [`topic`](WsTokenCandleEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsTokenCandleEventMessage, BuildError> {
        Ok(WsTokenCandleEventMessage {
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
