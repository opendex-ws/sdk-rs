pub use crate::prelude::*;

/// WebSocket message carrying `BOTS` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBotsEventMessage {
    pub data: BotsResponse,
    /// Event type. Always `BOTS`.
    pub event: WsBotsEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Bot-owned list, stats, trade, log, or balance-change full-state topic.
    pub topic: String,
}

impl WsBotsEventMessage {
    pub fn builder() -> WsBotsEventMessageBuilder {
        <WsBotsEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBotsEventMessageBuilder {
    data: Option<BotsResponse>,
    event: Option<WsBotsEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBotsEventMessageBuilder {
    pub fn data(mut self, value: BotsResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBotsEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBotsEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBotsEventMessageBuilder::data)
    /// - [`event`](WsBotsEventMessageBuilder::event)
    /// - [`meta`](WsBotsEventMessageBuilder::meta)
    /// - [`topic`](WsBotsEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsBotsEventMessage, BuildError> {
        Ok(WsBotsEventMessage {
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
