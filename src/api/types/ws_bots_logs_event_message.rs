pub use crate::prelude::*;

/// WebSocket message carrying `BOTS_LOGS` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBotsLogsEventMessage {
    pub data: BotLogsResponse,
    /// Event type. Always `BOTS_LOGS`.
    pub event: WsBotsLogsEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Bot-owned list, stats, trade, log, or balance-change full-state topic.
    pub topic: String,
}

impl WsBotsLogsEventMessage {
    pub fn builder() -> WsBotsLogsEventMessageBuilder {
        <WsBotsLogsEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBotsLogsEventMessageBuilder {
    data: Option<BotLogsResponse>,
    event: Option<WsBotsLogsEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBotsLogsEventMessageBuilder {
    pub fn data(mut self, value: BotLogsResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBotsLogsEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBotsLogsEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBotsLogsEventMessageBuilder::data)
    /// - [`event`](WsBotsLogsEventMessageBuilder::event)
    /// - [`meta`](WsBotsLogsEventMessageBuilder::meta)
    /// - [`topic`](WsBotsLogsEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsBotsLogsEventMessage, BuildError> {
        Ok(WsBotsLogsEventMessage {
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
