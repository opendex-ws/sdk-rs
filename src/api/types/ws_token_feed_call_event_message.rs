pub use crate::prelude::*;

/// WebSocket message carrying `TOKEN_FEED_CALL` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTokenFeedCallEventMessage {
    pub data: WatchlistCallItem,
    /// Event type. Always `TOKEN_FEED_CALL`.
    pub event: WsTokenFeedCallEventMessageEvent,
    pub meta: TokenWatchlistFeedMeta,
    /// Token-scoped watchlist feed topic emitted as `token:{chain}:{address}:feed`.
    pub topic: String,
}

impl WsTokenFeedCallEventMessage {
    pub fn builder() -> WsTokenFeedCallEventMessageBuilder {
        <WsTokenFeedCallEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTokenFeedCallEventMessageBuilder {
    data: Option<WatchlistCallItem>,
    event: Option<WsTokenFeedCallEventMessageEvent>,
    meta: Option<TokenWatchlistFeedMeta>,
    topic: Option<String>,
}

impl WsTokenFeedCallEventMessageBuilder {
    pub fn data(mut self, value: WatchlistCallItem) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsTokenFeedCallEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsTokenFeedCallEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsTokenFeedCallEventMessageBuilder::data)
    /// - [`event`](WsTokenFeedCallEventMessageBuilder::event)
    /// - [`meta`](WsTokenFeedCallEventMessageBuilder::meta)
    /// - [`topic`](WsTokenFeedCallEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsTokenFeedCallEventMessage, BuildError> {
        Ok(WsTokenFeedCallEventMessage {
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
