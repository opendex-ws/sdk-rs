pub use crate::prelude::*;

/// Broadcast frame carrying a scanner token snapshot for a subscribed WebSocket scanner topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastScannerTokensEvent {
    /// Complete scanner snapshot with the current token list and scanner feed statistics.
    pub data: ScannerListResponse,
    /// Event name for this frame; always `SCANNER_TOKENS`.
    pub event: WsBroadcastScannerTokensEventEvent,
    /// Metadata for the scanner subscription. `endCursor` is required; when supplied, `view` identifies the scanner view and `windowId` identifies the subscription. Use `windowId` to distinguish concurrent subscriptions on the same topic.
    pub meta: ScannerWsMeta,
    /// Subscribed scanner topic: `scanner:tokens`, `scanner:trenches`, or `scanner:lookup`. Frames use the bare topic; correlate concurrent subscriptions with `meta.windowId`.
    pub topic: String,
}

impl WsBroadcastScannerTokensEvent {
    pub fn builder() -> WsBroadcastScannerTokensEventBuilder {
        <WsBroadcastScannerTokensEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastScannerTokensEventBuilder {
    data: Option<ScannerListResponse>,
    event: Option<WsBroadcastScannerTokensEventEvent>,
    meta: Option<ScannerWsMeta>,
    topic: Option<String>,
}

impl WsBroadcastScannerTokensEventBuilder {
    pub fn data(mut self, value: ScannerListResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastScannerTokensEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastScannerTokensEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastScannerTokensEventBuilder::data)
    /// - [`event`](WsBroadcastScannerTokensEventBuilder::event)
    /// - [`meta`](WsBroadcastScannerTokensEventBuilder::meta)
    /// - [`topic`](WsBroadcastScannerTokensEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastScannerTokensEvent, BuildError> {
        Ok(WsBroadcastScannerTokensEvent {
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
