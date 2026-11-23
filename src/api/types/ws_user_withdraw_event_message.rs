pub use crate::prelude::*;

/// WebSocket message carrying `USER_WITHDRAW` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsUserWithdrawEventMessage {
    pub data: WsUserTransfer,
    /// Event type. Always `USER_WITHDRAW`.
    pub event: WsUserWithdrawEventMessageEvent,
    /// Authenticated user topic emitted as `user:{userId}`.
    pub topic: String,
}

impl WsUserWithdrawEventMessage {
    pub fn builder() -> WsUserWithdrawEventMessageBuilder {
        <WsUserWithdrawEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsUserWithdrawEventMessageBuilder {
    data: Option<WsUserTransfer>,
    event: Option<WsUserWithdrawEventMessageEvent>,
    topic: Option<String>,
}

impl WsUserWithdrawEventMessageBuilder {
    pub fn data(mut self, value: WsUserTransfer) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsUserWithdrawEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsUserWithdrawEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsUserWithdrawEventMessageBuilder::data)
    /// - [`event`](WsUserWithdrawEventMessageBuilder::event)
    /// - [`topic`](WsUserWithdrawEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsUserWithdrawEventMessage, BuildError> {
        Ok(WsUserWithdrawEventMessage {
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
