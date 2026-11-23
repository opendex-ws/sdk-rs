pub use crate::prelude::*;

/// WebSocket message carrying `SCANNER_OVERVIEW` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsScannerOverviewEventMessage {
    pub data: MarketOverviewResponse,
    /// Event type. Always `SCANNER_OVERVIEW`.
    pub event: WsScannerOverviewEventMessageEvent,
    /// Scanner market-statistics snapshot topic.
    pub topic: WsScannerOverviewEventMessageTopic,
}

impl WsScannerOverviewEventMessage {
    pub fn builder() -> WsScannerOverviewEventMessageBuilder {
        <WsScannerOverviewEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsScannerOverviewEventMessageBuilder {
    data: Option<MarketOverviewResponse>,
    event: Option<WsScannerOverviewEventMessageEvent>,
    topic: Option<WsScannerOverviewEventMessageTopic>,
}

impl WsScannerOverviewEventMessageBuilder {
    pub fn data(mut self, value: MarketOverviewResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsScannerOverviewEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn topic(mut self, value: WsScannerOverviewEventMessageTopic) -> Self {
        self.topic = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsScannerOverviewEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsScannerOverviewEventMessageBuilder::data)
    /// - [`event`](WsScannerOverviewEventMessageBuilder::event)
    /// - [`topic`](WsScannerOverviewEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsScannerOverviewEventMessage, BuildError> {
        Ok(WsScannerOverviewEventMessage {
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
