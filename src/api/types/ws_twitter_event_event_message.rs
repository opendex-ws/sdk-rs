pub use crate::prelude::*;

/// WebSocket message carrying `TWITTER_EVENT` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTwitterEventEventMessage {
    pub data: TwitterEvent,
    /// Event type. Always `TWITTER_EVENT`.
    pub event: WsTwitterEventEventMessageEvent,
    /// X tracker event topic: `twitter:feed` or `twitter:personal`, with the canonical filter suffix echoed when subscribed with params.
    pub topic: String,
}

impl WsTwitterEventEventMessage {
    pub fn builder() -> WsTwitterEventEventMessageBuilder {
        <WsTwitterEventEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTwitterEventEventMessageBuilder {
    data: Option<TwitterEvent>,
    event: Option<WsTwitterEventEventMessageEvent>,
    topic: Option<String>,
}

impl WsTwitterEventEventMessageBuilder {
    pub fn data(mut self, value: TwitterEvent) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsTwitterEventEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsTwitterEventEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsTwitterEventEventMessageBuilder::data)
    /// - [`event`](WsTwitterEventEventMessageBuilder::event)
    /// - [`topic`](WsTwitterEventEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsTwitterEventEventMessage, BuildError> {
        Ok(WsTwitterEventEventMessage {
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
