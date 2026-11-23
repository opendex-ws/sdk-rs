pub use crate::prelude::*;

/// Broadcast frame containing scanner token updates for a subscribed scanner topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastScannerUpdateEvent {
    /// Changed scanner token rows for the subscribed window. Each item is a complete `ScannerItem`; this is an incremental update, not a full-window snapshot. Use `SCANNER_TOKENS` for the authoritative current window contents.
    pub data: ScannerItemsUpdate,
    /// Always `SCANNER_UPDATE` for this broadcast frame.
    pub event: WsBroadcastScannerUpdateEventEvent,
    /// Metadata for the scanner subscription. Includes the required `endCursor` and may include `view` and `windowId`; use `windowId` to distinguish concurrent subscriptions on the same topic.
    pub meta: ScannerWsMeta,
    /// Subscribed scanner topic: `scanner:tokens`, `scanner:trenches`, or `scanner:lookup`. Frames use the bare subscribed topic; use `meta.windowId` to distinguish concurrent subscriptions to the same topic.
    pub topic: String,
}

impl WsBroadcastScannerUpdateEvent {
    pub fn builder() -> WsBroadcastScannerUpdateEventBuilder {
        <WsBroadcastScannerUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastScannerUpdateEventBuilder {
    data: Option<ScannerItemsUpdate>,
    event: Option<WsBroadcastScannerUpdateEventEvent>,
    meta: Option<ScannerWsMeta>,
    topic: Option<String>,
}

impl WsBroadcastScannerUpdateEventBuilder {
    pub fn data(mut self, value: ScannerItemsUpdate) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastScannerUpdateEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastScannerUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastScannerUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastScannerUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastScannerUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastScannerUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastScannerUpdateEvent, BuildError> {
        Ok(WsBroadcastScannerUpdateEvent {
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
