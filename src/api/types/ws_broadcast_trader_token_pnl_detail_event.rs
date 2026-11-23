pub use crate::prelude::*;

/// Live v2 WebSocket frame containing a trader token PnL detail snapshot for the subscribed topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTraderTokenPnlDetailEvent {
    /// Complete profit-and-loss details for the subscribed trader, token, chain, and time range, including snapshot metrics and the token position item.
    pub data: TraderTokenPnlDetailResponse,
    /// Event discriminator, always `TRADER_TOKEN_PNL_DETAIL` for this frame type.
    pub event: WsBroadcastTraderTokenPnlDetailEventEvent,
    /// Metadata for the live subscription window, including its identifier and cursor boundaries. These cursors describe the live window, not pagination within `data`; `startCursor` is optional generally, but trader analytics frames omit it and use `endCursor` as the window cursor.
    pub meta: LivecursorWindowMeta,
    /// Exact-key topic for the subscribed token PnL detail stream, formatted as `traders:{chain}:{wallet}:tokens:{token}:pnl`.
    pub topic: String,
}

impl WsBroadcastTraderTokenPnlDetailEvent {
    pub fn builder() -> WsBroadcastTraderTokenPnlDetailEventBuilder {
        <WsBroadcastTraderTokenPnlDetailEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTraderTokenPnlDetailEventBuilder {
    data: Option<TraderTokenPnlDetailResponse>,
    event: Option<WsBroadcastTraderTokenPnlDetailEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastTraderTokenPnlDetailEventBuilder {
    pub fn data(mut self, value: TraderTokenPnlDetailResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTraderTokenPnlDetailEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastTraderTokenPnlDetailEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTraderTokenPnlDetailEventBuilder::data)
    /// - [`event`](WsBroadcastTraderTokenPnlDetailEventBuilder::event)
    /// - [`meta`](WsBroadcastTraderTokenPnlDetailEventBuilder::meta)
    /// - [`topic`](WsBroadcastTraderTokenPnlDetailEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTraderTokenPnlDetailEvent, BuildError> {
        Ok(WsBroadcastTraderTokenPnlDetailEvent {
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
