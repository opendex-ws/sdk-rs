pub use crate::prelude::*;

/// Broadcast frame for a token-scoped watchlist call on the v2 WebSocket. It includes the `TOKEN_FEED_CALL` event name, the subscribed token-feed topic, the call item, and metadata identifying the source and canonical token.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTokenFeedCallEvent {
    /// Watchlist call record for this token feed event, including its identifier, caller information, and call details.
    pub data: WatchlistCallItem,
    /// Event type. Always `TOKEN_FEED_CALL`.
    pub event: WsBroadcastTokenFeedCallEventEvent,
    /// Identifies the token and feed context for this event, including the chain (`SOL` and `RH`) and token address.
    pub meta: TokenWatchlistFeedMeta,
    /// Token-scoped feed topic for this frame, formatted as `token:{chain}:{address}:feed`, where `{chain}` identifies the chain and `{address}` identifies the token represented by `data`.
    pub topic: String,
}

impl WsBroadcastTokenFeedCallEvent {
    pub fn builder() -> WsBroadcastTokenFeedCallEventBuilder {
        <WsBroadcastTokenFeedCallEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTokenFeedCallEventBuilder {
    data: Option<WatchlistCallItem>,
    event: Option<WsBroadcastTokenFeedCallEventEvent>,
    meta: Option<TokenWatchlistFeedMeta>,
    topic: Option<String>,
}

impl WsBroadcastTokenFeedCallEventBuilder {
    pub fn data(mut self, value: WatchlistCallItem) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTokenFeedCallEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: TokenWatchlistFeedMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTokenFeedCallEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTokenFeedCallEventBuilder::data)
    /// - [`event`](WsBroadcastTokenFeedCallEventBuilder::event)
    /// - [`meta`](WsBroadcastTokenFeedCallEventBuilder::meta)
    /// - [`topic`](WsBroadcastTokenFeedCallEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTokenFeedCallEvent, BuildError> {
        Ok(WsBroadcastTokenFeedCallEvent {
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
