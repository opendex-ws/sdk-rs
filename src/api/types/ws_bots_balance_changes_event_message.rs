pub use crate::prelude::*;

/// WebSocket message carrying `BOTS_BALANCE_CHANGES` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBotsBalanceChangesEventMessage {
    pub data: BotBalanceChangesResponse,
    /// Event type. Always `BOTS_BALANCE_CHANGES`.
    pub event: WsBotsBalanceChangesEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Bot-owned list, stats, trade, log, or balance-change full-state topic.
    pub topic: String,
}

impl WsBotsBalanceChangesEventMessage {
    pub fn builder() -> WsBotsBalanceChangesEventMessageBuilder {
        <WsBotsBalanceChangesEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBotsBalanceChangesEventMessageBuilder {
    data: Option<BotBalanceChangesResponse>,
    event: Option<WsBotsBalanceChangesEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBotsBalanceChangesEventMessageBuilder {
    pub fn data(mut self, value: BotBalanceChangesResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBotsBalanceChangesEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBotsBalanceChangesEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBotsBalanceChangesEventMessageBuilder::data)
    /// - [`event`](WsBotsBalanceChangesEventMessageBuilder::event)
    /// - [`meta`](WsBotsBalanceChangesEventMessageBuilder::meta)
    /// - [`topic`](WsBotsBalanceChangesEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsBotsBalanceChangesEventMessage, BuildError> {
        Ok(WsBotsBalanceChangesEventMessage {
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
