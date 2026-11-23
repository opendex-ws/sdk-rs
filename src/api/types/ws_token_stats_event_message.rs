pub use crate::prelude::*;

/// WebSocket message carrying `TOKEN_STATS` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTokenStatsEventMessage {
    pub data: TokenSnapshot,
    /// Event type. Always `TOKEN_STATS`.
    pub event: WsTokenStatsEventMessageEvent,
    pub meta: TokenTopicMeta,
    /// Token stats topic emitted as `token:{chain}:{address}:stats`.
    pub topic: String,
}

impl WsTokenStatsEventMessage {
    pub fn builder() -> WsTokenStatsEventMessageBuilder {
        <WsTokenStatsEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTokenStatsEventMessageBuilder {
    data: Option<TokenSnapshot>,
    event: Option<WsTokenStatsEventMessageEvent>,
    meta: Option<TokenTopicMeta>,
    topic: Option<String>,
}

impl WsTokenStatsEventMessageBuilder {
    pub fn data(mut self, value: TokenSnapshot) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsTokenStatsEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsTokenStatsEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsTokenStatsEventMessageBuilder::data)
    /// - [`event`](WsTokenStatsEventMessageBuilder::event)
    /// - [`meta`](WsTokenStatsEventMessageBuilder::meta)
    /// - [`topic`](WsTokenStatsEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsTokenStatsEventMessage, BuildError> {
        Ok(WsTokenStatsEventMessage {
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
