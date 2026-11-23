pub use crate::prelude::*;

/// Live WebSocket frame sent to an authenticated user after a trade target is successfully added. It identifies the `USER_TRADE_UPDATE` event and includes the refreshed trade, target-add details, update metadata, and user topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeTargetAddedUserTradeUpdateEvent {
    /// Payload emitted for the `TARGET_ADDED` lifecycle after a target is added and the trade is refreshed. It contains the refreshed visible trade and details of the added target, including the `AddTarget` request, applied settings, and resulting target.
    pub data: WsBroadcastTradeTargetAddedUserTradeUpdateEventData,
    /// Always `USER_TRADE_UPDATE`, identifying this frame as a user trade update.
    pub event: WsBroadcastTradeTargetAddedUserTradeUpdateEventEvent,
    /// Metadata identifying the trade lifecycle transition, affected and removed trade IDs, and when this frame was emitted.
    pub meta: WsBroadcastTradeTargetAddedUserTradeUpdateEventMeta,
    /// Authenticated user topic receiving the frame, formatted as `user:{userId}` where `userId` is a UUID.
    pub topic: String,
}

impl WsBroadcastTradeTargetAddedUserTradeUpdateEvent {
    pub fn builder() -> WsBroadcastTradeTargetAddedUserTradeUpdateEventBuilder {
        <WsBroadcastTradeTargetAddedUserTradeUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeTargetAddedUserTradeUpdateEventBuilder {
    data: Option<WsBroadcastTradeTargetAddedUserTradeUpdateEventData>,
    event: Option<WsBroadcastTradeTargetAddedUserTradeUpdateEventEvent>,
    meta: Option<WsBroadcastTradeTargetAddedUserTradeUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeTargetAddedUserTradeUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeTargetAddedUserTradeUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTradeTargetAddedUserTradeUpdateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeTargetAddedUserTradeUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeTargetAddedUserTradeUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeTargetAddedUserTradeUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeTargetAddedUserTradeUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeTargetAddedUserTradeUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeTargetAddedUserTradeUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeTargetAddedUserTradeUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeTargetAddedUserTradeUpdateEvent {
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
