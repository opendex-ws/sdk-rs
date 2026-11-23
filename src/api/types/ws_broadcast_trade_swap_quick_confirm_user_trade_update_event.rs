pub use crate::prelude::*;

/// Broadcast frame sent on an authenticated user WebSocket topic when a trade receives a Solana swap quick-confirmation update.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEvent {
    /// Payload for a `USER_TRADE_UPDATE` frame with `tradeUpdate` set to `SWAP_QUICK_CONFIRM`. Includes the affected active or completed trade and its Solana swap quick-confirmation details.
    pub data: WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventData,
    /// Always `USER_TRADE_UPDATE` for this broadcast frame.
    pub event: WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventEvent,
    /// Metadata for a `SWAP_QUICK_CONFIRM` user-trade update. `affectedTradeIds` identifies the trade in `data.trade`, `removedTradeIds` is empty, and `emittedAt` is the frame emission timestamp. Refresh the affected trade rather than removing it.
    pub meta: WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventMeta,
    /// Authenticated user WebSocket topic for the recipient, formatted as `user:{userId}`, where `userId` is a UUID.
    pub topic: String,
}

impl WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEvent {
    pub fn builder() -> WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventBuilder {
        <WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventBuilder {
    data: Option<WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventData>,
    event: Option<WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventEvent>,
    meta: Option<WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(
        mut self,
        value: WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventEvent,
    ) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEvent {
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
