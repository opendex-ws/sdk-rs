pub use crate::prelude::*;

/// WebSocket message carrying `SCANNER_UPDATE` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsScannerUpdateEventMessage {
    pub data: ScannerItemsUpdate,
    /// Event type. Always `SCANNER_UPDATE`.
    pub event: WsScannerUpdateEventMessageEvent,
    pub meta: ScannerWsMeta,
    /// Scanner WebSocket topic. Frames are emitted on the bare subscribed topic; concurrent scanner subscriptions are discriminated by `meta.windowId` from the subscribe ack.
    pub topic: String,
}

impl WsScannerUpdateEventMessage {
    pub fn builder() -> WsScannerUpdateEventMessageBuilder {
        <WsScannerUpdateEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsScannerUpdateEventMessageBuilder {
    data: Option<ScannerItemsUpdate>,
    event: Option<WsScannerUpdateEventMessageEvent>,
    meta: Option<ScannerWsMeta>,
    topic: Option<String>,
}

impl WsScannerUpdateEventMessageBuilder {
    pub fn data(mut self, value: ScannerItemsUpdate) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsScannerUpdateEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: ScannerWsMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsScannerUpdateEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsScannerUpdateEventMessageBuilder::data)
    /// - [`event`](WsScannerUpdateEventMessageBuilder::event)
    /// - [`meta`](WsScannerUpdateEventMessageBuilder::meta)
    /// - [`topic`](WsScannerUpdateEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsScannerUpdateEventMessage, BuildError> {
        Ok(WsScannerUpdateEventMessage {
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
