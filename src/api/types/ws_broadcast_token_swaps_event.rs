pub use crate::prelude::*;

/// Broadcast frame containing a token swap update for a subscribed v2 WebSocket token-swaps topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTokenSwapsEvent {
    /// A single token swap record for the subscribed token-swaps stream, including swap details, the swap ID, pair and wallet addresses, platform type, and outlier status.
    pub data: Vec<TokenSwap>,
    /// Event discriminator for a token swap frame; always `TOKEN_SWAPS`.
    pub event: WsBroadcastTokenSwapsEventEvent,
    /// Identifies the chain and token address for the subscribed token-swaps stream.
    pub meta: TokenTopicMeta,
    /// Topic carried by the frame, formatted as `token:{chain}:{address}:swaps`; use it to route token swap updates. For a pair-pinned subscription, `{address}` may be the originally subscribed pair address.
    pub topic: String,
}

impl WsBroadcastTokenSwapsEvent {
    pub fn builder() -> WsBroadcastTokenSwapsEventBuilder {
        <WsBroadcastTokenSwapsEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTokenSwapsEventBuilder {
    data: Option<Vec<TokenSwap>>,
    event: Option<WsBroadcastTokenSwapsEventEvent>,
    meta: Option<TokenTopicMeta>,
    topic: Option<String>,
}

impl WsBroadcastTokenSwapsEventBuilder {
    pub fn data(mut self, value: Vec<TokenSwap>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTokenSwapsEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastTokenSwapsEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTokenSwapsEventBuilder::data)
    /// - [`event`](WsBroadcastTokenSwapsEventBuilder::event)
    /// - [`meta`](WsBroadcastTokenSwapsEventBuilder::meta)
    /// - [`topic`](WsBroadcastTokenSwapsEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTokenSwapsEvent, BuildError> {
        Ok(WsBroadcastTokenSwapsEvent {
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
