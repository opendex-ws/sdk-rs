pub use crate::prelude::*;

/// WebSocket message carrying `SCANNER_OVERVIEW` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastScannerOverviewEvent {
    pub data: MarketOverviewResponse,
    /// Event type. Always `SCANNER_OVERVIEW`.
    pub event: WsBroadcastScannerOverviewEventEvent,
    /// Scanner market-statistics snapshot topic.
    pub topic: WsBroadcastScannerOverviewEventTopic,
}

impl WsBroadcastScannerOverviewEvent {
    pub fn builder() -> WsBroadcastScannerOverviewEventBuilder {
        <WsBroadcastScannerOverviewEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastScannerOverviewEventBuilder {
    data: Option<MarketOverviewResponse>,
    event: Option<WsBroadcastScannerOverviewEventEvent>,
    topic: Option<WsBroadcastScannerOverviewEventTopic>,
}

impl WsBroadcastScannerOverviewEventBuilder {
    pub fn data(mut self, value: MarketOverviewResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastScannerOverviewEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn topic(mut self, value: WsBroadcastScannerOverviewEventTopic) -> Self {
        self.topic = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastScannerOverviewEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastScannerOverviewEventBuilder::data)
    /// - [`event`](WsBroadcastScannerOverviewEventBuilder::event)
    /// - [`topic`](WsBroadcastScannerOverviewEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastScannerOverviewEvent, BuildError> {
        Ok(WsBroadcastScannerOverviewEvent {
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
