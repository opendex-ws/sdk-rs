pub use crate::prelude::*;

/// WebSocket message carrying `TRADER_TOKEN_PNL_DETAIL` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTraderTokenPnlDetailEventMessage {
    pub data: TraderTokenPnlDetailResponse,
    /// Event type. Always `TRADER_TOKEN_PNL_DETAIL`.
    pub event: WsTraderTokenPnlDetailEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Public exact-key trader analytics livecursor topic.
    pub topic: String,
}

impl WsTraderTokenPnlDetailEventMessage {
    pub fn builder() -> WsTraderTokenPnlDetailEventMessageBuilder {
        <WsTraderTokenPnlDetailEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTraderTokenPnlDetailEventMessageBuilder {
    data: Option<TraderTokenPnlDetailResponse>,
    event: Option<WsTraderTokenPnlDetailEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsTraderTokenPnlDetailEventMessageBuilder {
    pub fn data(mut self, value: TraderTokenPnlDetailResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsTraderTokenPnlDetailEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsTraderTokenPnlDetailEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsTraderTokenPnlDetailEventMessageBuilder::data)
    /// - [`event`](WsTraderTokenPnlDetailEventMessageBuilder::event)
    /// - [`meta`](WsTraderTokenPnlDetailEventMessageBuilder::meta)
    /// - [`topic`](WsTraderTokenPnlDetailEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsTraderTokenPnlDetailEventMessage, BuildError> {
        Ok(WsTraderTokenPnlDetailEventMessage {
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
