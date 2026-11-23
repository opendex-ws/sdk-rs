pub use crate::prelude::*;

/// Asynchronous authenticated WebSocket broadcast on the `user:{userId}` topic after trade settings are updated. The frame contains the refreshed trade, the submitted settings, the settings applied by the server, and update metadata.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeSettingsUpdatedUserTradeUpdateEvent {
    /// Payload for a `SETTINGS_UPDATED` user-trade frame, containing the affected active or completed trade and details of the settings update. The details include the `UPDATE_SETTINGS` action, the submitted settings request, and the settings reported as applied; the applied-settings diff may be empty.
    pub data: WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventData,
    /// Event type. Always `USER_TRADE_UPDATE`.
    pub event: WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventEvent,
    /// Metadata for the `SETTINGS_UPDATED` trade lifecycle, including the emission timestamp and IDs for refreshed or removed trades. `tradeUpdate` is `SETTINGS_UPDATED`; `affectedTradeIds` lists refreshed trades, while `removedTradeIds` lists trades removed from the represented list scope.
    pub meta: WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventMeta,
    /// Authenticated user topic for the frame, formatted as `user:{userId}`, where `userId` is the user's UUID.
    pub topic: String,
}

impl WsBroadcastTradeSettingsUpdatedUserTradeUpdateEvent {
    pub fn builder() -> WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventBuilder {
        <WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventBuilder {
    data: Option<WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventData>,
    event: Option<WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventEvent>,
    meta: Option<WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventMeta>,
    topic: Option<String>,
}

impl WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventBuilder {
    pub fn data(mut self, value: WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(
        mut self,
        value: WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventEvent,
    ) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSettingsUpdatedUserTradeUpdateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventBuilder::data)
    /// - [`event`](WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventBuilder::event)
    /// - [`meta`](WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventBuilder::meta)
    /// - [`topic`](WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTradeSettingsUpdatedUserTradeUpdateEvent, BuildError> {
        Ok(WsBroadcastTradeSettingsUpdatedUserTradeUpdateEvent {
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
