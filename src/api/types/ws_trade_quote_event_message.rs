pub use crate::prelude::*;

/// WebSocket message carrying `TRADE_QUOTE` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTradeQuoteEventMessage {
    pub data: TradeQuoteStreamFrame,
    /// Event type. Always `TRADE_QUOTE`.
    pub event: WsTradeQuoteEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Quote-stream topic emitted as `quote:{chain}:{token}`.
    pub topic: String,
}

impl WsTradeQuoteEventMessage {
    pub fn builder() -> WsTradeQuoteEventMessageBuilder {
        <WsTradeQuoteEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTradeQuoteEventMessageBuilder {
    data: Option<TradeQuoteStreamFrame>,
    event: Option<WsTradeQuoteEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsTradeQuoteEventMessageBuilder {
    pub fn data(mut self, value: TradeQuoteStreamFrame) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsTradeQuoteEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsTradeQuoteEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsTradeQuoteEventMessageBuilder::data)
    /// - [`event`](WsTradeQuoteEventMessageBuilder::event)
    /// - [`meta`](WsTradeQuoteEventMessageBuilder::meta)
    /// - [`topic`](WsTradeQuoteEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsTradeQuoteEventMessage, BuildError> {
        Ok(WsTradeQuoteEventMessage {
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
