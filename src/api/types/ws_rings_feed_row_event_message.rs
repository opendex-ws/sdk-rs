pub use crate::prelude::*;

/// WebSocket message carrying `RINGS_FEED_ROW` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsRingsFeedRowEventMessage {
    pub data: RingFeedRow,
    /// Event type. Always `RINGS_FEED_ROW`.
    pub event: WsRingsFeedRowEventMessageEvent,
    /// Privacy-ring activity topic `rings:feed`, with an optional filter suffix.
    pub topic: String,
}

impl WsRingsFeedRowEventMessage {
    pub fn builder() -> WsRingsFeedRowEventMessageBuilder {
        <WsRingsFeedRowEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsRingsFeedRowEventMessageBuilder {
    data: Option<RingFeedRow>,
    event: Option<WsRingsFeedRowEventMessageEvent>,
    topic: Option<String>,
}

impl WsRingsFeedRowEventMessageBuilder {
    pub fn data(mut self, value: RingFeedRow) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsRingsFeedRowEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsRingsFeedRowEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsRingsFeedRowEventMessageBuilder::data)
    /// - [`event`](WsRingsFeedRowEventMessageBuilder::event)
    /// - [`topic`](WsRingsFeedRowEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsRingsFeedRowEventMessage, BuildError> {
        Ok(WsRingsFeedRowEventMessage {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            event: self
                .event
                .ok_or_else(|| BuildError::missing_field("event"))?,
            topic: self
                .topic
                .ok_or_else(|| BuildError::missing_field("topic"))?,
        })
    }
}
