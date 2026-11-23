pub use crate::prelude::*;

/// WebSocket message carrying `SCANNER_TOKENS` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsScannerTokensEventMessage {
    pub data: ScannerListResponse,
    /// Event type. Always `SCANNER_TOKENS`.
    pub event: WsScannerTokensEventMessageEvent,
    pub meta: ScannerWsMeta,
    /// Scanner WebSocket topic. Frames are emitted on the bare subscribed topic; concurrent scanner subscriptions are discriminated by `meta.windowId` from the subscribe ack.
    pub topic: String,
}

impl WsScannerTokensEventMessage {
    pub fn builder() -> WsScannerTokensEventMessageBuilder {
        <WsScannerTokensEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsScannerTokensEventMessageBuilder {
    data: Option<ScannerListResponse>,
    event: Option<WsScannerTokensEventMessageEvent>,
    meta: Option<ScannerWsMeta>,
    topic: Option<String>,
}

impl WsScannerTokensEventMessageBuilder {
    pub fn data(mut self, value: ScannerListResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsScannerTokensEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsScannerTokensEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsScannerTokensEventMessageBuilder::data)
    /// - [`event`](WsScannerTokensEventMessageBuilder::event)
    /// - [`meta`](WsScannerTokensEventMessageBuilder::meta)
    /// - [`topic`](WsScannerTokensEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsScannerTokensEventMessage, BuildError> {
        Ok(WsScannerTokensEventMessage {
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
