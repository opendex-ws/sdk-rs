pub use crate::prelude::*;

/// Asynchronous WebSocket frame carrying an authenticated user's wallet balances on the user's private `user:{userId}` topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastUserBalanceEvent {
    /// The authenticated user's current wallet list and the balance update that triggered this frame, including the affected wallet, chain, updated assets, and their block numbers.
    pub data: WsUserBalance,
    /// Identifies this frame as a `USER_BALANCE` wallet balance event.
    pub event: WsBroadcastUserBalanceEventEvent,
    /// Private WebSocket topic for the authenticated user, formatted as `user:{userId}`, where `userId` is the user's UUID. Clients may use this topic only for the corresponding authorized user.
    pub topic: String,
}

impl WsBroadcastUserBalanceEvent {
    pub fn builder() -> WsBroadcastUserBalanceEventBuilder {
        <WsBroadcastUserBalanceEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastUserBalanceEventBuilder {
    data: Option<WsUserBalance>,
    event: Option<WsBroadcastUserBalanceEventEvent>,
    topic: Option<String>,
}

impl WsBroadcastUserBalanceEventBuilder {
    pub fn data(mut self, value: WsUserBalance) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastUserBalanceEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastUserBalanceEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastUserBalanceEventBuilder::data)
    /// - [`event`](WsBroadcastUserBalanceEventBuilder::event)
    /// - [`topic`](WsBroadcastUserBalanceEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastUserBalanceEvent, BuildError> {
        Ok(WsBroadcastUserBalanceEvent {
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
