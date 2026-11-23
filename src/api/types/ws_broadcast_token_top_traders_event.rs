pub use crate::prelude::*;

/// WebSocket broadcast frame containing the current complete top-traders snapshot for a token. It is sent to subscribers of the token’s top-traders topic, not returned by HTTP.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTokenTopTradersEvent {
    /// Current snapshot of the token’s top traders.
    pub data: TokenTopTradersSnapshot,
    /// Identifies this frame as a token top-traders update.
    pub event: WsBroadcastTokenTopTradersEventEvent,
    /// Identifies the chain and token address to which this top-traders snapshot applies.
    pub meta: TokenTopicMeta,
    /// Identifies the token top-traders subscription topic in the form `token:{chain}:{address}:top_traders`.
    pub topic: String,
}

impl WsBroadcastTokenTopTradersEvent {
    pub fn builder() -> WsBroadcastTokenTopTradersEventBuilder {
        <WsBroadcastTokenTopTradersEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTokenTopTradersEventBuilder {
    data: Option<TokenTopTradersSnapshot>,
    event: Option<WsBroadcastTokenTopTradersEventEvent>,
    meta: Option<TokenTopicMeta>,
    topic: Option<String>,
}

impl WsBroadcastTokenTopTradersEventBuilder {
    pub fn data(mut self, value: TokenTopTradersSnapshot) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTokenTopTradersEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastTokenTopTradersEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTokenTopTradersEventBuilder::data)
    /// - [`event`](WsBroadcastTokenTopTradersEventBuilder::event)
    /// - [`meta`](WsBroadcastTokenTopTradersEventBuilder::meta)
    /// - [`topic`](WsBroadcastTokenTopTradersEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTokenTopTradersEvent, BuildError> {
        Ok(WsBroadcastTokenTopTradersEvent {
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
