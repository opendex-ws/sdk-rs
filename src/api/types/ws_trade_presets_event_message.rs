pub use crate::prelude::*;

/// WebSocket message carrying `TRADE_PRESETS` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTradePresetsEventMessage {
    pub data: TradePresetsResponse,
    /// Event type. Always `TRADE_PRESETS`.
    pub event: WsTradePresetsEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Authenticated user topic emitted as `user:{userId}`.
    pub topic: String,
}

impl WsTradePresetsEventMessage {
    pub fn builder() -> WsTradePresetsEventMessageBuilder {
        <WsTradePresetsEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTradePresetsEventMessageBuilder {
    data: Option<TradePresetsResponse>,
    event: Option<WsTradePresetsEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsTradePresetsEventMessageBuilder {
    pub fn data(mut self, value: TradePresetsResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsTradePresetsEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsTradePresetsEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsTradePresetsEventMessageBuilder::data)
    /// - [`event`](WsTradePresetsEventMessageBuilder::event)
    /// - [`meta`](WsTradePresetsEventMessageBuilder::meta)
    /// - [`topic`](WsTradePresetsEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsTradePresetsEventMessage, BuildError> {
        Ok(WsTradePresetsEventMessage {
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
