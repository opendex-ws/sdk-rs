pub use crate::prelude::*;

/// WebSocket broadcast frame for live token market-price updates. It identifies the event and token stream and carries the current market snapshot in `data`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTokenPriceEvent {
    /// Latest live market snapshot for the token, including its current price quote and market statistics.
    pub data: TokenMarketLiveSnapshot,
    /// Identifies this frame as a token price update; always `TOKEN_PRICE`.
    pub event: WsBroadcastTokenPriceEventEvent,
    /// Identifies the token stream to which this price update applies, including its chain and token address.
    pub meta: TokenTopicMeta,
    /// Identifies the token price stream as `token:{chain}:{address}:price`, where `{chain}` is the chain name and `{address}` is the canonical token address. Pair-address subscription aliases resolve to the corresponding canonical token topic.
    pub topic: String,
}

impl WsBroadcastTokenPriceEvent {
    pub fn builder() -> WsBroadcastTokenPriceEventBuilder {
        <WsBroadcastTokenPriceEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTokenPriceEventBuilder {
    data: Option<TokenMarketLiveSnapshot>,
    event: Option<WsBroadcastTokenPriceEventEvent>,
    meta: Option<TokenTopicMeta>,
    topic: Option<String>,
}

impl WsBroadcastTokenPriceEventBuilder {
    pub fn data(mut self, value: TokenMarketLiveSnapshot) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTokenPriceEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastTokenPriceEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTokenPriceEventBuilder::data)
    /// - [`event`](WsBroadcastTokenPriceEventBuilder::event)
    /// - [`meta`](WsBroadcastTokenPriceEventBuilder::meta)
    /// - [`topic`](WsBroadcastTokenPriceEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTokenPriceEvent, BuildError> {
        Ok(WsBroadcastTokenPriceEvent {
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
