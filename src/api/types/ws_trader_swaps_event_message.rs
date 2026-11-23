pub use crate::prelude::*;

/// WebSocket message carrying `TRADER_SWAPS` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTraderSwapsEventMessage {
    pub data: TraderTokenSwapsResponse,
    /// Event type. Always `TRADER_SWAPS`.
    pub event: WsTraderSwapsEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Public exact-key trader analytics livecursor topic.
    pub topic: String,
}

impl WsTraderSwapsEventMessage {
    pub fn builder() -> WsTraderSwapsEventMessageBuilder {
        <WsTraderSwapsEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTraderSwapsEventMessageBuilder {
    data: Option<TraderTokenSwapsResponse>,
    event: Option<WsTraderSwapsEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsTraderSwapsEventMessageBuilder {
    pub fn data(mut self, value: TraderTokenSwapsResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsTraderSwapsEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsTraderSwapsEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsTraderSwapsEventMessageBuilder::data)
    /// - [`event`](WsTraderSwapsEventMessageBuilder::event)
    /// - [`meta`](WsTraderSwapsEventMessageBuilder::meta)
    /// - [`topic`](WsTraderSwapsEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsTraderSwapsEventMessage, BuildError> {
        Ok(WsTraderSwapsEventMessage {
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
