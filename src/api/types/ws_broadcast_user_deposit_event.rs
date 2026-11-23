pub use crate::prelude::*;

/// Asynchronous WebSocket frame carrying a confirmed deposit on the user's private `user:{userId}` topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastUserDepositEvent {
    /// Confirmed deposit transfer data, including addresses, token amount, USD value, and chain names. This object does not include a nested `event` field.
    pub data: WsUserTransfer,
    /// Identifies this frame as a `USER_DEPOSIT` confirmed-deposit event.
    pub event: WsBroadcastUserDepositEventEvent,
    /// Private WebSocket topic for the authenticated user, formatted as `user:{userId}`, where `userId` is the user's UUID. Clients may use this topic only for the corresponding authorized user.
    pub topic: String,
}

impl WsBroadcastUserDepositEvent {
    pub fn builder() -> WsBroadcastUserDepositEventBuilder {
        <WsBroadcastUserDepositEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastUserDepositEventBuilder {
    data: Option<WsUserTransfer>,
    event: Option<WsBroadcastUserDepositEventEvent>,
    topic: Option<String>,
}

impl WsBroadcastUserDepositEventBuilder {
    pub fn data(mut self, value: WsUserTransfer) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastUserDepositEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastUserDepositEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastUserDepositEventBuilder::data)
    /// - [`event`](WsBroadcastUserDepositEventBuilder::event)
    /// - [`topic`](WsBroadcastUserDepositEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastUserDepositEvent, BuildError> {
        Ok(WsBroadcastUserDepositEvent {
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
