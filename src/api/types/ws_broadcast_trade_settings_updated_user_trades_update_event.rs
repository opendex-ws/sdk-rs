pub use crate::prelude::*;

/// Broadcast frame sent on the authenticated user-trades WebSocket topic after trade settings are successfully updated. It identifies the `USER_TRADES_UPDATE` event, the represented trade-list scope, refreshed and removed trade IDs, the resulting visible trades, and the applied settings change.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeSettingsUpdatedUserTradesUpdateEvent {
    /// Payload for a settings-update broadcast, containing refreshed trades for the active or completed scope identified by `meta.tradeScope` and details of the settings change. Use `meta.affectedTradeIds` and `meta.removedTradeIds` to reconcile the list.
    pub data: WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventData,
    /// Event name; always `USER_TRADES_UPDATE` for this frame.
    pub event: WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventEvent,
    /// Metadata for this `USER_TRADES_UPDATE` frame, identifying the `SETTINGS_UPDATED` lifecycle, the `ACTIVE` or `COMPLETED` scope represented by `data.trades`, the trade IDs refreshed or removed from that scope, and when the server emitted the frame.
    pub meta: WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventMeta,
    /// Authenticated user-trades WebSocket topic in the form `trades:{userId}`, where `userId` is the user's UUID.
    pub topic: String,
}

impl WsBroadcastTradeSettingsUpdatedUserTradesUpdateEvent {
    pub fn builder() -> WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventBuilder {
        <WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventBuilder {
    data: Option<WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventData>,
    event: Option<WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventEvent>,
    meta: Option<WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(
        mut self,
        value: WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventEvent,
    ) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSettingsUpdatedUserTradesUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeSettingsUpdatedUserTradesUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeSettingsUpdatedUserTradesUpdateEvent {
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
