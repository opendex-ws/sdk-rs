pub use crate::prelude::*;

/// Asynchronous WebSocket frame carrying a confirmed withdraw on the user's private `user:{userId}` topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastUserWithdrawEvent {
    /// Confirmed withdraw transfer data, including addresses, token amount, USD value, and chain names. This object does not include a nested `event` field.
    pub data: WsUserTransfer,
    /// Identifies this frame as a `USER_WITHDRAW` confirmed-withdraw event.
    pub event: WsBroadcastUserWithdrawEventEvent,
    /// Private WebSocket topic for the authenticated user, formatted as `user:{userId}`, where `userId` is the user's UUID. Clients may use this topic only for the corresponding authorized user.
    pub topic: String,
}

impl WsBroadcastUserWithdrawEvent {
    pub fn builder() -> WsBroadcastUserWithdrawEventBuilder {
        <WsBroadcastUserWithdrawEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastUserWithdrawEventBuilder {
    data: Option<WsUserTransfer>,
    event: Option<WsBroadcastUserWithdrawEventEvent>,
    topic: Option<String>,
}

impl WsBroadcastUserWithdrawEventBuilder {
    pub fn data(mut self, value: WsUserTransfer) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastUserWithdrawEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastUserWithdrawEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastUserWithdrawEventBuilder::data)
    /// - [`event`](WsBroadcastUserWithdrawEventBuilder::event)
    /// - [`topic`](WsBroadcastUserWithdrawEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastUserWithdrawEvent, BuildError> {
        Ok(WsBroadcastUserWithdrawEvent {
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
