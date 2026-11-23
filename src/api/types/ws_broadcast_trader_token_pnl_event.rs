pub use crate::prelude::*;

/// Asynchronous WebSocket frame emitted for a subscribed trader/token PnL live data window. It identifies the subscription topic and event, carries the current PnL response, and includes metadata for correlating the update with its live window.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTraderTokenPnlEvent {
    /// Trader/token PnL snapshot with cursor-paginated token-position items for this WebSocket update.
    pub data: TraderTokenPnlResponse,
    /// Identifies this frame as a trader token PnL update.
    pub event: WsBroadcastTraderTokenPnlEventEvent,
    /// Live-window metadata: `windowId` identifies the window, `endCursor` echoes the subscribed end selector independently of snapshot pagination, and `startCursor` appears only for fixed windows.
    pub meta: LivecursorWindowMeta,
    /// Topic identifying the subscribed trader and token analytics stream. It has the form `traders:{traderKey}:{tokenKey}:{view}`, where `view` is `overview`, `swaps`, `tokens`, `tokens:{tokenKey}:swaps`, or `tokens:{tokenKey}:pnl`.
    pub topic: String,
}

impl WsBroadcastTraderTokenPnlEvent {
    pub fn builder() -> WsBroadcastTraderTokenPnlEventBuilder {
        <WsBroadcastTraderTokenPnlEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTraderTokenPnlEventBuilder {
    data: Option<TraderTokenPnlResponse>,
    event: Option<WsBroadcastTraderTokenPnlEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastTraderTokenPnlEventBuilder {
    pub fn data(mut self, value: TraderTokenPnlResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTraderTokenPnlEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastTraderTokenPnlEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTraderTokenPnlEventBuilder::data)
    /// - [`event`](WsBroadcastTraderTokenPnlEventBuilder::event)
    /// - [`meta`](WsBroadcastTraderTokenPnlEventBuilder::meta)
    /// - [`topic`](WsBroadcastTraderTokenPnlEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTraderTokenPnlEvent, BuildError> {
        Ok(WsBroadcastTraderTokenPnlEvent {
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
