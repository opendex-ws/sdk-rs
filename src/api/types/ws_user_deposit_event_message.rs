pub use crate::prelude::*;

/// WebSocket message carrying `USER_DEPOSIT` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsUserDepositEventMessage {
    pub data: WsUserTransfer,
    /// Event type. Always `USER_DEPOSIT`.
    pub event: WsUserDepositEventMessageEvent,
    /// Authenticated user topic emitted as `user:{userId}`.
    pub topic: String,
}

impl WsUserDepositEventMessage {
    pub fn builder() -> WsUserDepositEventMessageBuilder {
        <WsUserDepositEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsUserDepositEventMessageBuilder {
    data: Option<WsUserTransfer>,
    event: Option<WsUserDepositEventMessageEvent>,
    topic: Option<String>,
}

impl WsUserDepositEventMessageBuilder {
    pub fn data(mut self, value: WsUserTransfer) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsUserDepositEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsUserDepositEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsUserDepositEventMessageBuilder::data)
    /// - [`event`](WsUserDepositEventMessageBuilder::event)
    /// - [`topic`](WsUserDepositEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsUserDepositEventMessage, BuildError> {
        Ok(WsUserDepositEventMessage {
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
