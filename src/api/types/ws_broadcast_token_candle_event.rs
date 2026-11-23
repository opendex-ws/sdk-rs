pub use crate::prelude::*;

/// WebSocket broadcast frame for token candle updates.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTokenCandleEvent {
    /// Token candle data for the subscribed token and pair, timeframe, and mode (`price` or `marketCap`), including OHLCV candle records, a `hasMore` indicator, and the `priceFormat` display hint.
    pub data: TokenCandleUpdate,
    /// Always `TOKEN_CANDLE` for this broadcast frame.
    pub event: WsBroadcastTokenCandleEventEvent,
    /// Metadata identifying the canonical chain, token address, pair address, timeframe, and mode (`price` or `marketCap`) for the candle data. Use these values to associate the frame with the correct subscription and candle series.
    pub meta: TokenCandleMeta,
    /// Canonical token-candle topic in the form `token:{chain}:{address}:candle:{timeframe}:{mode}`, where mode is `price` or `marketCap`.
    pub topic: String,
}

impl WsBroadcastTokenCandleEvent {
    pub fn builder() -> WsBroadcastTokenCandleEventBuilder {
        <WsBroadcastTokenCandleEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTokenCandleEventBuilder {
    data: Option<TokenCandleUpdate>,
    event: Option<WsBroadcastTokenCandleEventEvent>,
    meta: Option<TokenCandleMeta>,
    topic: Option<String>,
}

impl WsBroadcastTokenCandleEventBuilder {
    pub fn data(mut self, value: TokenCandleUpdate) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTokenCandleEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastTokenCandleEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTokenCandleEventBuilder::data)
    /// - [`event`](WsBroadcastTokenCandleEventBuilder::event)
    /// - [`meta`](WsBroadcastTokenCandleEventBuilder::meta)
    /// - [`topic`](WsBroadcastTokenCandleEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTokenCandleEvent, BuildError> {
        Ok(WsBroadcastTokenCandleEvent {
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
