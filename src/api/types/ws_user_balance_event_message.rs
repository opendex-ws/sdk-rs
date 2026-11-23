pub use crate::prelude::*;

/// WebSocket message carrying `USER_BALANCE` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsUserBalanceEventMessage {
    pub data: WsUserBalance,
    /// Event type. Always `USER_BALANCE`.
    pub event: WsUserBalanceEventMessageEvent,
    /// Authenticated user topic emitted as `user:{userId}`.
    pub topic: String,
}

impl WsUserBalanceEventMessage {
    pub fn builder() -> WsUserBalanceEventMessageBuilder {
        <WsUserBalanceEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsUserBalanceEventMessageBuilder {
    data: Option<WsUserBalance>,
    event: Option<WsUserBalanceEventMessageEvent>,
    topic: Option<String>,
}

impl WsUserBalanceEventMessageBuilder {
    pub fn data(mut self, value: WsUserBalance) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsUserBalanceEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsUserBalanceEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsUserBalanceEventMessageBuilder::data)
    /// - [`event`](WsUserBalanceEventMessageBuilder::event)
    /// - [`topic`](WsUserBalanceEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsUserBalanceEventMessage, BuildError> {
        Ok(WsUserBalanceEventMessage {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            event: self
                .event
                .ok_or_else(|| BuildError::missing_field("event"))?,
            topic: self
                .topic
                .ok_or_else(|| BuildError::missing_field("topic"))?,
        })
    }
}
