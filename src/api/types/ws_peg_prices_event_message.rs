pub use crate::prelude::*;

/// WebSocket message carrying `PEG_PRICES` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsPegPricesEventMessage {
    pub data: NativePricesResponse,
    /// Event type. Always `PEG_PRICES`.
    pub event: WsPegPricesEventMessageEvent,
    /// Peg-price broadcast topic.
    pub topic: WsPegPricesEventMessageTopic,
}

impl WsPegPricesEventMessage {
    pub fn builder() -> WsPegPricesEventMessageBuilder {
        <WsPegPricesEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsPegPricesEventMessageBuilder {
    data: Option<NativePricesResponse>,
    event: Option<WsPegPricesEventMessageEvent>,
    topic: Option<WsPegPricesEventMessageTopic>,
}

impl WsPegPricesEventMessageBuilder {
    pub fn data(mut self, value: NativePricesResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsPegPricesEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn topic(mut self, value: WsPegPricesEventMessageTopic) -> Self {
        self.topic = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsPegPricesEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsPegPricesEventMessageBuilder::data)
    /// - [`event`](WsPegPricesEventMessageBuilder::event)
    /// - [`topic`](WsPegPricesEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsPegPricesEventMessage, BuildError> {
        Ok(WsPegPricesEventMessage {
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
