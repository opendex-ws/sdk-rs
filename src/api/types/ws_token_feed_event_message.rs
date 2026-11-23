pub use crate::prelude::*;

/// WebSocket message carrying `TOKEN_FEED` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTokenFeedEventMessage {
    pub data: TokenCallsResponse,
    /// Event type. Always `TOKEN_FEED`.
    pub event: WsTokenFeedEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Token-scoped watchlist feed topic emitted as `token:{chain}:{address}:feed`.
    pub topic: String,
}

impl WsTokenFeedEventMessage {
    pub fn builder() -> WsTokenFeedEventMessageBuilder {
        <WsTokenFeedEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTokenFeedEventMessageBuilder {
    data: Option<TokenCallsResponse>,
    event: Option<WsTokenFeedEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsTokenFeedEventMessageBuilder {
    pub fn data(mut self, value: TokenCallsResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsTokenFeedEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsTokenFeedEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsTokenFeedEventMessageBuilder::data)
    /// - [`event`](WsTokenFeedEventMessageBuilder::event)
    /// - [`meta`](WsTokenFeedEventMessageBuilder::meta)
    /// - [`topic`](WsTokenFeedEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsTokenFeedEventMessage, BuildError> {
        Ok(WsTokenFeedEventMessage {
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
