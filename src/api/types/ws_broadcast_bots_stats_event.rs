pub use crate::prelude::*;

/// WebSocket broadcast frame for a bot-statistics subscription. It identifies the topic and event, includes live subscription-window metadata, and returns the statistics in `data`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastBotsStatsEvent {
    /// Aggregate bot statistics for the subscribed `bots:stats` topic, including USD bought, USD sold, USD fees, USD profit, wins, losses, and trades.
    pub data: BotStats,
    /// Event discriminator for this WebSocket frame; always `BOTS_STATS`.
    pub event: WsBroadcastBotsStatsEventEvent,
    /// Metadata for the live `bots:stats` subscription window. `windowId` identifies the resolved window, `endCursor` is always an empty string, and `startCursor` may be omitted or `null`.
    pub meta: LivecursorWindowMeta,
    /// WebSocket subscription topic for this frame. Always `bots:stats`, regardless of filters applied to the subscribed statistics.
    pub topic: WsBroadcastBotsStatsEventTopic,
}

impl WsBroadcastBotsStatsEvent {
    pub fn builder() -> WsBroadcastBotsStatsEventBuilder {
        <WsBroadcastBotsStatsEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastBotsStatsEventBuilder {
    data: Option<BotStats>,
    event: Option<WsBroadcastBotsStatsEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<WsBroadcastBotsStatsEventTopic>,
}

impl WsBroadcastBotsStatsEventBuilder {
    pub fn data(mut self, value: BotStats) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastBotsStatsEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: LivecursorWindowMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: WsBroadcastBotsStatsEventTopic) -> Self {
        self.topic = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastBotsStatsEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastBotsStatsEventBuilder::data)
    /// - [`event`](WsBroadcastBotsStatsEventBuilder::event)
    /// - [`meta`](WsBroadcastBotsStatsEventBuilder::meta)
    /// - [`topic`](WsBroadcastBotsStatsEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastBotsStatsEvent, BuildError> {
        Ok(WsBroadcastBotsStatsEvent {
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
