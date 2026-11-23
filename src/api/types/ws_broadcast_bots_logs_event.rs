pub use crate::prelude::*;

/// Broadcast frame containing bot log data for a subscribed WebSocket topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastBotsLogsEvent {
    /// Full bot logs response for the subscribed topic, including the cursor-paginated `logs` collection.
    pub data: BotLogsResponse,
    /// Event discriminator for this WebSocket frame; always `BOTS_LOGS`.
    pub event: WsBroadcastBotsLogsEventEvent,
    /// Live-window metadata: `windowId` identifies the window, `endCursor` echoes the subscribed end selector independently of snapshot pagination, and `startCursor` appears only for fixed windows.
    pub meta: LivecursorWindowMeta,
    /// Topic for the bot data being broadcast. Supported forms include `bots:list`, `bots:stats`, `bots:logs`, `bots:balance-changes`, `bots:trades:active`, `bots:trades:completed`, and bot-specific forms using `<botId>:` before `logs`, `balance-changes`, or `trades:active|completed`.
    pub topic: String,
}

impl WsBroadcastBotsLogsEvent {
    pub fn builder() -> WsBroadcastBotsLogsEventBuilder {
        <WsBroadcastBotsLogsEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastBotsLogsEventBuilder {
    data: Option<BotLogsResponse>,
    event: Option<WsBroadcastBotsLogsEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastBotsLogsEventBuilder {
    pub fn data(mut self, value: BotLogsResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastBotsLogsEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastBotsLogsEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastBotsLogsEventBuilder::data)
    /// - [`event`](WsBroadcastBotsLogsEventBuilder::event)
    /// - [`meta`](WsBroadcastBotsLogsEventBuilder::meta)
    /// - [`topic`](WsBroadcastBotsLogsEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastBotsLogsEvent, BuildError> {
        Ok(WsBroadcastBotsLogsEvent {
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
