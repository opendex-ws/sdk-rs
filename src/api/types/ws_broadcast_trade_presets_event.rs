pub use crate::prelude::*;

/// Broadcast frame containing the authenticated user's current trade presets for a `TRADE_PRESETS` WebSocket event.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradePresetsEvent {
    /// Complete current trade preset set for the authenticated user, keyed by `S1`, `S2`, and `S3`. An unconfigured slot is `null`.
    pub data: TradePresetsResponse,
    /// Identifies this frame as a trade-presets update.
    pub event: WsBroadcastTradePresetsEventEvent,
    /// Metadata identifying the subscribed livecursor window and its selectors: `windowId`, the subscribed `endCursor`, and the optional requested `startCursor`.
    pub meta: LivecursorWindowMeta,
    /// Authenticated user topic carrying this frame, formatted as `user:{userId}`, where `userId` is the authenticated user's UUID.
    pub topic: String,
}

impl WsBroadcastTradePresetsEvent {
    pub fn builder() -> WsBroadcastTradePresetsEventBuilder {
        <WsBroadcastTradePresetsEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradePresetsEventBuilder {
    data: Option<TradePresetsResponse>,
    event: Option<WsBroadcastTradePresetsEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradePresetsEventBuilder {
    pub fn data(mut self, value: TradePresetsResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTradePresetsEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: LivecursorWindowMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradePresetsEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradePresetsEventBuilder::data)
    /// - [`event`](WsBroadcastTradePresetsEventBuilder::event)
    /// - [`meta`](WsBroadcastTradePresetsEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradePresetsEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradePresetsEvent, BuildError> {
        Ok(WsBroadcastTradePresetsEvent {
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
