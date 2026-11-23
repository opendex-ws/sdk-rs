pub use crate::prelude::*;

/// WebSocket message carrying `TRADER_TOKEN_PNL` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTraderTokenPnlEventMessage {
    pub data: TraderTokenPnlResponse,
    /// Event type. Always `TRADER_TOKEN_PNL`.
    pub event: WsTraderTokenPnlEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Public exact-key trader analytics livecursor topic.
    pub topic: String,
}

impl WsTraderTokenPnlEventMessage {
    pub fn builder() -> WsTraderTokenPnlEventMessageBuilder {
        <WsTraderTokenPnlEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTraderTokenPnlEventMessageBuilder {
    data: Option<TraderTokenPnlResponse>,
    event: Option<WsTraderTokenPnlEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsTraderTokenPnlEventMessageBuilder {
    pub fn data(mut self, value: TraderTokenPnlResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsTraderTokenPnlEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsTraderTokenPnlEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsTraderTokenPnlEventMessageBuilder::data)
    /// - [`event`](WsTraderTokenPnlEventMessageBuilder::event)
    /// - [`meta`](WsTraderTokenPnlEventMessageBuilder::meta)
    /// - [`topic`](WsTraderTokenPnlEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsTraderTokenPnlEventMessage, BuildError> {
        Ok(WsTraderTokenPnlEventMessage {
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
