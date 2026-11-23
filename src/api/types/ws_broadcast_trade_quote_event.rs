pub use crate::prelude::*;

/// WebSocket message carrying `TRADE_QUOTE` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeQuoteEvent {
    pub data: TradeQuoteStreamFrame,
    /// Event type. Always `TRADE_QUOTE`.
    pub event: WsBroadcastTradeQuoteEventEvent,
    pub meta: LivecursorWindowMeta,
    /// Quote-stream topic emitted as `quote:{chain}:{token}`.
    pub topic: String,
}

impl WsBroadcastTradeQuoteEvent {
    pub fn builder() -> WsBroadcastTradeQuoteEventBuilder {
        <WsBroadcastTradeQuoteEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeQuoteEventBuilder {
    data: Option<TradeQuoteStreamFrame>,
    event: Option<WsBroadcastTradeQuoteEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeQuoteEventBuilder {
    pub fn data(mut self, value: TradeQuoteStreamFrame) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTradeQuoteEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastTradeQuoteEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeQuoteEventBuilder::data)
    /// - [`event`](WsBroadcastTradeQuoteEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeQuoteEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeQuoteEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeQuoteEvent, BuildError> {
        Ok(WsBroadcastTradeQuoteEvent {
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
