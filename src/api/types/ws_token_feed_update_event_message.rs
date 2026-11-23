pub use crate::prelude::*;

/// WebSocket message carrying `TOKEN_FEED_UPDATE` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTokenFeedUpdateEventMessage {
    pub data: WatchlistCallItem,
    /// Event type. Always `TOKEN_FEED_UPDATE`.
    pub event: WsTokenFeedUpdateEventMessageEvent,
    pub meta: TokenWatchlistFeedMeta,
    /// Token-scoped watchlist feed topic emitted as `token:{chain}:{address}:feed`.
    pub topic: String,
}

impl WsTokenFeedUpdateEventMessage {
    pub fn builder() -> WsTokenFeedUpdateEventMessageBuilder {
        <WsTokenFeedUpdateEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTokenFeedUpdateEventMessageBuilder {
    data: Option<WatchlistCallItem>,
    event: Option<WsTokenFeedUpdateEventMessageEvent>,
    meta: Option<TokenWatchlistFeedMeta>,
    topic: Option<String>,
}

impl WsTokenFeedUpdateEventMessageBuilder {
    pub fn data(mut self, value: WatchlistCallItem) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsTokenFeedUpdateEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsTokenFeedUpdateEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsTokenFeedUpdateEventMessageBuilder::data)
    /// - [`event`](WsTokenFeedUpdateEventMessageBuilder::event)
    /// - [`meta`](WsTokenFeedUpdateEventMessageBuilder::meta)
    /// - [`topic`](WsTokenFeedUpdateEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsTokenFeedUpdateEventMessage, BuildError> {
        Ok(WsTokenFeedUpdateEventMessage {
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
