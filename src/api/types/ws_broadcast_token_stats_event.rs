pub use crate::prelude::*;

/// A `TOKEN_STATS` WebSocket broadcast frame containing the token’s current full snapshot and metadata identifying the token stream.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTokenStatsEvent {
    /// Latest token snapshot for the `TOKEN_STATS` broadcast, including the token’s current market and status information.
    pub data: TokenSnapshot,
    /// Identifies this broadcast as a token statistics snapshot.
    pub event: WsBroadcastTokenStatsEventEvent,
    /// Identifies the chain and token address associated with this `TOKEN_STATS` broadcast.
    pub meta: TokenTopicMeta,
    /// Identifies the token statistics stream as `token:{chain}:{address}:stats`. `{chain}` is a supported chain name, and `{address}` is the token address or, for a pair-pinned subscription, the pair address. Pair-pinned streams continue following the pair’s current pool.
    pub topic: String,
}

impl WsBroadcastTokenStatsEvent {
    pub fn builder() -> WsBroadcastTokenStatsEventBuilder {
        <WsBroadcastTokenStatsEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTokenStatsEventBuilder {
    data: Option<TokenSnapshot>,
    event: Option<WsBroadcastTokenStatsEventEvent>,
    meta: Option<TokenTopicMeta>,
    topic: Option<String>,
}

impl WsBroadcastTokenStatsEventBuilder {
    pub fn data(mut self, value: TokenSnapshot) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTokenStatsEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastTokenStatsEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTokenStatsEventBuilder::data)
    /// - [`event`](WsBroadcastTokenStatsEventBuilder::event)
    /// - [`meta`](WsBroadcastTokenStatsEventBuilder::meta)
    /// - [`topic`](WsBroadcastTokenStatsEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTokenStatsEvent, BuildError> {
        Ok(WsBroadcastTokenStatsEvent {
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
