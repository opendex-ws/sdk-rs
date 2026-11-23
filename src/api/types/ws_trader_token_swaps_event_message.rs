pub use crate::prelude::*;

/// WebSocket message carrying `TRADER_TOKEN_SWAPS` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTraderTokenSwapsEventMessage {
    pub data: TraderTokenSwapsResponse,
    /// Event type. Always `TRADER_TOKEN_SWAPS`.
    pub event: WsTraderTokenSwapsEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Public exact-key trader analytics livecursor topic.
    pub topic: String,
}

impl WsTraderTokenSwapsEventMessage {
    pub fn builder() -> WsTraderTokenSwapsEventMessageBuilder {
        <WsTraderTokenSwapsEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTraderTokenSwapsEventMessageBuilder {
    data: Option<TraderTokenSwapsResponse>,
    event: Option<WsTraderTokenSwapsEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsTraderTokenSwapsEventMessageBuilder {
    pub fn data(mut self, value: TraderTokenSwapsResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsTraderTokenSwapsEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsTraderTokenSwapsEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsTraderTokenSwapsEventMessageBuilder::data)
    /// - [`event`](WsTraderTokenSwapsEventMessageBuilder::event)
    /// - [`meta`](WsTraderTokenSwapsEventMessageBuilder::meta)
    /// - [`topic`](WsTraderTokenSwapsEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsTraderTokenSwapsEventMessage, BuildError> {
        Ok(WsTraderTokenSwapsEventMessage {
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
