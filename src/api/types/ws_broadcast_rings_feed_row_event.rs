pub use crate::prelude::*;

/// WebSocket message carrying `RINGS_FEED_ROW` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastRingsFeedRowEvent {
    pub data: RingFeedRow,
    /// Event type. Always `RINGS_FEED_ROW`.
    pub event: WsBroadcastRingsFeedRowEventEvent,
    /// Privacy-ring activity topic `rings:feed`, with an optional filter suffix.
    pub topic: String,
}

impl WsBroadcastRingsFeedRowEvent {
    pub fn builder() -> WsBroadcastRingsFeedRowEventBuilder {
        <WsBroadcastRingsFeedRowEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastRingsFeedRowEventBuilder {
    data: Option<RingFeedRow>,
    event: Option<WsBroadcastRingsFeedRowEventEvent>,
    topic: Option<String>,
}

impl WsBroadcastRingsFeedRowEventBuilder {
    pub fn data(mut self, value: RingFeedRow) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastRingsFeedRowEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastRingsFeedRowEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastRingsFeedRowEventBuilder::data)
    /// - [`event`](WsBroadcastRingsFeedRowEventBuilder::event)
    /// - [`topic`](WsBroadcastRingsFeedRowEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastRingsFeedRowEvent, BuildError> {
        Ok(WsBroadcastRingsFeedRowEvent {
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
