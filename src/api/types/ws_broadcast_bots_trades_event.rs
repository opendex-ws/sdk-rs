pub use crate::prelude::*;

/// Broadcast frame carrying the current trade response for a bot-trades WebSocket subscription.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastBotsTradesEvent {
    /// Trade data for the subscribed topic, using the active- or completed-trades response shape and its cursor pagination.
    pub data: BotsTradesLivecursorResponse,
    /// Event discriminator for this WebSocket frame; always `BOTS_TRADES`.
    pub event: WsBroadcastBotsTradesEventEvent,
    /// Metadata identifying the subscribed live window. `windowId` identifies the window, `endCursor` is its subscribed end boundary, and `startCursor` is the optional start boundary; it may be `null` or omitted when no start boundary is set.
    pub meta: LivecursorWindowMeta,
    /// Topic identifying the bot-trades stream. Allowed forms are `bots:trades:active`, `bots:trades:completed`, `<botId>:trades:active`, and `<botId>:trades:completed`.
    pub topic: String,
}

impl WsBroadcastBotsTradesEvent {
    pub fn builder() -> WsBroadcastBotsTradesEventBuilder {
        <WsBroadcastBotsTradesEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastBotsTradesEventBuilder {
    data: Option<BotsTradesLivecursorResponse>,
    event: Option<WsBroadcastBotsTradesEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastBotsTradesEventBuilder {
    pub fn data(mut self, value: BotsTradesLivecursorResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastBotsTradesEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastBotsTradesEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastBotsTradesEventBuilder::data)
    /// - [`event`](WsBroadcastBotsTradesEventBuilder::event)
    /// - [`meta`](WsBroadcastBotsTradesEventBuilder::meta)
    /// - [`topic`](WsBroadcastBotsTradesEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastBotsTradesEvent, BuildError> {
        Ok(WsBroadcastBotsTradesEvent {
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
