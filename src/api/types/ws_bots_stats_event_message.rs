pub use crate::prelude::*;

/// WebSocket message carrying `BOTS_STATS` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBotsStatsEventMessage {
    pub data: BotStats,
    /// Event type. Always `BOTS_STATS`.
    pub event: WsBotsStatsEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Aggregate bot statistics topic.
    pub topic: WsBotsStatsEventMessageTopic,
}

impl WsBotsStatsEventMessage {
    pub fn builder() -> WsBotsStatsEventMessageBuilder {
        <WsBotsStatsEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBotsStatsEventMessageBuilder {
    data: Option<BotStats>,
    event: Option<WsBotsStatsEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<WsBotsStatsEventMessageTopic>,
}

impl WsBotsStatsEventMessageBuilder {
    pub fn data(mut self, value: BotStats) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBotsStatsEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: LivecursorWindowMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: WsBotsStatsEventMessageTopic) -> Self {
        self.topic = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBotsStatsEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBotsStatsEventMessageBuilder::data)
    /// - [`event`](WsBotsStatsEventMessageBuilder::event)
    /// - [`meta`](WsBotsStatsEventMessageBuilder::meta)
    /// - [`topic`](WsBotsStatsEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsBotsStatsEventMessage, BuildError> {
        Ok(WsBotsStatsEventMessage {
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
