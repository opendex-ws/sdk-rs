pub use crate::prelude::*;

/// WebSocket frame containing a trader swap snapshot for a subscribed analytics topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTraderSwapsEvent {
    /// Cursor-paginated swap results for the trader identified by the subscription topic.
    pub data: TraderTokenSwapsResponse,
    /// Event name for this broadcast frame; always `TRADER_SWAPS`.
    pub event: WsBroadcastTraderSwapsEventEvent,
    /// Live-window metadata: `windowId` identifies the window, `endCursor` echoes the subscribed end selector independently of snapshot pagination, and `startCursor` appears only for fixed windows.
    pub meta: LivecursorWindowMeta,
    /// Exact topic identifying the subscribed trader swap stream, normally `traders:{chain}:{wallet}:swaps`.
    pub topic: String,
}

impl WsBroadcastTraderSwapsEvent {
    pub fn builder() -> WsBroadcastTraderSwapsEventBuilder {
        <WsBroadcastTraderSwapsEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTraderSwapsEventBuilder {
    data: Option<TraderTokenSwapsResponse>,
    event: Option<WsBroadcastTraderSwapsEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastTraderSwapsEventBuilder {
    pub fn data(mut self, value: TraderTokenSwapsResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTraderSwapsEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastTraderSwapsEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTraderSwapsEventBuilder::data)
    /// - [`event`](WsBroadcastTraderSwapsEventBuilder::event)
    /// - [`meta`](WsBroadcastTraderSwapsEventBuilder::meta)
    /// - [`topic`](WsBroadcastTraderSwapsEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTraderSwapsEvent, BuildError> {
        Ok(WsBroadcastTraderSwapsEvent {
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
