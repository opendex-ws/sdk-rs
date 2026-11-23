pub use crate::prelude::*;

/// Full-state WebSocket frame for a bot-related subscription. The `event` is `BOTS`, and `data` contains the current bot response for the subscribed topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastBotsEvent {
    /// Full response for the subscribed bot topic, including the cursor-paginated `bots` collection.
    pub data: BotsResponse,
    /// Event discriminator for this WebSocket frame. Always `BOTS`; use it to route the message.
    pub event: WsBroadcastBotsEventEvent,
    /// Metadata identifying the subscribed window and its cursor bounds. `windowId` identifies the window, `endCursor` is the subscribed end selector, and `startCursor` contains the lower selector when present; it is omitted when no start cursor is set.
    pub meta: LivecursorWindowMeta,
    /// Identifies the bot data represented by this broadcast. Values follow the supported `bots:list`, `bots:stats`, `bots:logs`, `bots:balance-changes`, `bots:trades:active`, and `bots:trades:completed` forms, including bot-scoped variants such as `bots:{bot}:logs`.
    pub topic: String,
}

impl WsBroadcastBotsEvent {
    pub fn builder() -> WsBroadcastBotsEventBuilder {
        <WsBroadcastBotsEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastBotsEventBuilder {
    data: Option<BotsResponse>,
    event: Option<WsBroadcastBotsEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastBotsEventBuilder {
    pub fn data(mut self, value: BotsResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastBotsEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastBotsEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastBotsEventBuilder::data)
    /// - [`event`](WsBroadcastBotsEventBuilder::event)
    /// - [`meta`](WsBroadcastBotsEventBuilder::meta)
    /// - [`topic`](WsBroadcastBotsEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastBotsEvent, BuildError> {
        Ok(WsBroadcastBotsEvent {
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
