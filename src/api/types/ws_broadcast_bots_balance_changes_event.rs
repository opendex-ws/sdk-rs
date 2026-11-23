pub use crate::prelude::*;

/// Full-state WebSocket frame for bot balance-change subscriptions. It identifies the subscribed topic and event, includes the current balance-change response, and provides live subscription-window metadata.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastBotsBalanceChangesEvent {
    /// Balance-change data for the subscribed bots topic, including the cursor-paginated `balanceChanges` collection.
    pub data: BotBalanceChangesResponse,
    /// Event discriminator for routing this frame. Always `BOTS_BALANCE_CHANGES`.
    pub event: WsBroadcastBotsBalanceChangesEventEvent,
    /// Live-window metadata: `windowId` identifies the window, `endCursor` echoes the subscribed end selector independently of snapshot pagination, and `startCursor` appears only for fixed windows.
    pub meta: LivecursorWindowMeta,
    /// Topic for the bot data being broadcast. Valid forms include `bots:list`, `bots:stats`, `bots:logs`, `bots:balance-changes`, `bots:trades:active`, `bots:trades:completed`, or the corresponding bot-specific forms `<botId>:logs`, `<botId>:balance-changes`, `<botId>:trades:active`, and `<botId>:trades:completed`.
    pub topic: String,
}

impl WsBroadcastBotsBalanceChangesEvent {
    pub fn builder() -> WsBroadcastBotsBalanceChangesEventBuilder {
        <WsBroadcastBotsBalanceChangesEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastBotsBalanceChangesEventBuilder {
    data: Option<BotBalanceChangesResponse>,
    event: Option<WsBroadcastBotsBalanceChangesEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastBotsBalanceChangesEventBuilder {
    pub fn data(mut self, value: BotBalanceChangesResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastBotsBalanceChangesEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastBotsBalanceChangesEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastBotsBalanceChangesEventBuilder::data)
    /// - [`event`](WsBroadcastBotsBalanceChangesEventBuilder::event)
    /// - [`meta`](WsBroadcastBotsBalanceChangesEventBuilder::meta)
    /// - [`topic`](WsBroadcastBotsBalanceChangesEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastBotsBalanceChangesEvent, BuildError> {
        Ok(WsBroadcastBotsBalanceChangesEvent {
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
