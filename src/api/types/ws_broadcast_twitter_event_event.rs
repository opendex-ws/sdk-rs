pub use crate::prelude::*;

/// Asynchronous WebSocket frame emitted when a subscribed X/Twitter tracker receives a `TWITTER_EVENT`. Use `event` to identify the frame type, `topic` to identify the tracker stream, and `data` for the tracked event.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTwitterEventEvent {
    /// The tracked X/Twitter event, including its action, author, content, timestamps, and any available token or referenced-post details.
    pub data: TwitterEvent,
    /// The fixed event name for this frame; always `TWITTER_EVENT`.
    pub event: WsBroadcastTwitterEventEventEvent,
    /// The feed topic that produced the event: `twitter:feed` or `twitter:personal`, optionally followed by the canonical filter suffix.
    pub topic: String,
}

impl WsBroadcastTwitterEventEvent {
    pub fn builder() -> WsBroadcastTwitterEventEventBuilder {
        <WsBroadcastTwitterEventEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTwitterEventEventBuilder {
    data: Option<TwitterEvent>,
    event: Option<WsBroadcastTwitterEventEventEvent>,
    topic: Option<String>,
}

impl WsBroadcastTwitterEventEventBuilder {
    pub fn data(mut self, value: TwitterEvent) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTwitterEventEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTwitterEventEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTwitterEventEventBuilder::data)
    /// - [`event`](WsBroadcastTwitterEventEventBuilder::event)
    /// - [`topic`](WsBroadcastTwitterEventEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTwitterEventEvent, BuildError> {
        Ok(WsBroadcastTwitterEventEvent {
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
