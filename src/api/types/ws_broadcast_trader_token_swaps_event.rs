pub use crate::prelude::*;

/// Asynchronous WebSocket frame delivered for a subscribed `TRADER_TOKEN_SWAPS` stream. `data` contains trader/token swap records, and `meta` describes the live data window.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTraderTokenSwapsEvent {
    /// Cursor-paginated snapshot of swap records for the chain, trader wallet, and token identified by the subscription topic. It includes `swaps` and opaque `cursor`, `nextCursor`, and `prevCursor` pagination selectors; `swaps` may be empty, and `nextCursor` or `prevCursor` are omitted when unavailable.
    pub data: TraderTokenSwapsResponse,
    /// Event discriminator, always `TRADER_TOKEN_SWAPS` for this frame type.
    pub event: WsBroadcastTraderTokenSwapsEventEvent,
    /// Metadata describing the subscribed live data window, including its identifier and end selector.
    pub meta: LivecursorWindowMeta,
    /// Subscribed trader/token analytics topic in the form `traders:{traderKey}:{tokenKey}:{view}`. Supported views are `overview`, `swaps`, `tokens`, `tokens:{tokenKey}:swaps`, and `tokens:{tokenKey}:pnl`.
    pub topic: String,
}

impl WsBroadcastTraderTokenSwapsEvent {
    pub fn builder() -> WsBroadcastTraderTokenSwapsEventBuilder {
        <WsBroadcastTraderTokenSwapsEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTraderTokenSwapsEventBuilder {
    data: Option<TraderTokenSwapsResponse>,
    event: Option<WsBroadcastTraderTokenSwapsEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastTraderTokenSwapsEventBuilder {
    pub fn data(mut self, value: TraderTokenSwapsResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTraderTokenSwapsEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastTraderTokenSwapsEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTraderTokenSwapsEventBuilder::data)
    /// - [`event`](WsBroadcastTraderTokenSwapsEventBuilder::event)
    /// - [`meta`](WsBroadcastTraderTokenSwapsEventBuilder::meta)
    /// - [`topic`](WsBroadcastTraderTokenSwapsEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTraderTokenSwapsEvent, BuildError> {
        Ok(WsBroadcastTraderTokenSwapsEvent {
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
