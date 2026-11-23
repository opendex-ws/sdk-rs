pub use crate::prelude::*;

/// WebSocket message carrying `THESIS` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsThesisEventMessage {
    pub data: ThesisItem,
    /// Event type. Always `THESIS`.
    pub event: WsThesisEventMessageEvent,
    /// Thesis topic: `wallets:thesis` or `wallets:thesis:personal`, with the canonical filter suffix echoed when subscribed with params.
    pub topic: String,
}

impl WsThesisEventMessage {
    pub fn builder() -> WsThesisEventMessageBuilder {
        <WsThesisEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsThesisEventMessageBuilder {
    data: Option<ThesisItem>,
    event: Option<WsThesisEventMessageEvent>,
    topic: Option<String>,
}

impl WsThesisEventMessageBuilder {
    pub fn data(mut self, value: ThesisItem) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsThesisEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsThesisEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsThesisEventMessageBuilder::data)
    /// - [`event`](WsThesisEventMessageBuilder::event)
    /// - [`topic`](WsThesisEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsThesisEventMessage, BuildError> {
        Ok(WsThesisEventMessage {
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
