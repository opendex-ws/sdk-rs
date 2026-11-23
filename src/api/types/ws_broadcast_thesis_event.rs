pub use crate::prelude::*;

/// WebSocket message carrying `THESIS` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastThesisEvent {
    pub data: ThesisItem,
    /// Event type. Always `THESIS`.
    pub event: WsBroadcastThesisEventEvent,
    /// Thesis topic: `wallets:thesis` or `wallets:thesis:personal`, with the canonical filter suffix echoed when subscribed with params.
    pub topic: String,
}

impl WsBroadcastThesisEvent {
    pub fn builder() -> WsBroadcastThesisEventBuilder {
        <WsBroadcastThesisEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastThesisEventBuilder {
    data: Option<ThesisItem>,
    event: Option<WsBroadcastThesisEventEvent>,
    topic: Option<String>,
}

impl WsBroadcastThesisEventBuilder {
    pub fn data(mut self, value: ThesisItem) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastThesisEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastThesisEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastThesisEventBuilder::data)
    /// - [`event`](WsBroadcastThesisEventBuilder::event)
    /// - [`topic`](WsBroadcastThesisEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastThesisEvent, BuildError> {
        Ok(WsBroadcastThesisEvent {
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
