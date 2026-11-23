pub use crate::prelude::*;

/// WebSocket message carrying `BOTS_TRADES` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBotsTradesEventMessage {
    pub data: BotsTradesLivecursorResponse,
    /// Event type. Always `BOTS_TRADES`.
    pub event: WsBotsTradesEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Bot-owned list, stats, trade, log, or balance-change full-state topic.
    pub topic: String,
}

impl WsBotsTradesEventMessage {
    pub fn builder() -> WsBotsTradesEventMessageBuilder {
        <WsBotsTradesEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBotsTradesEventMessageBuilder {
    data: Option<BotsTradesLivecursorResponse>,
    event: Option<WsBotsTradesEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBotsTradesEventMessageBuilder {
    pub fn data(mut self, value: BotsTradesLivecursorResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBotsTradesEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBotsTradesEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBotsTradesEventMessageBuilder::data)
    /// - [`event`](WsBotsTradesEventMessageBuilder::event)
    /// - [`meta`](WsBotsTradesEventMessageBuilder::meta)
    /// - [`topic`](WsBotsTradesEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsBotsTradesEventMessage, BuildError> {
        Ok(WsBotsTradesEventMessage {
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
