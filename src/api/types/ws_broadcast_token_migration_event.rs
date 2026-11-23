pub use crate::prelude::*;

/// WebSocket frame announcing a token migration. It identifies the token topic and event type and provides a full snapshot of the destination pair with migration details.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTokenMigrationEvent {
    /// Full token snapshot for the migrated-to pair, together with migration details identifying the chain, token, source pair, destination pair, and destination platform.
    pub data: TokenMigrationUpdate,
    /// Event type for this frame; always `TOKEN_MIGRATION`.
    pub event: WsBroadcastTokenMigrationEventEvent,
    /// Chain and token address identifying the token associated with this migration broadcast.
    pub meta: TokenTopicMeta,
    /// Token migration stream topic formatted as `token:{chain}:{address}:migration`. `{chain}` is `SOL` or `RH`; `{address}` is the canonical token address. Subscribe to this exact topic to receive `TOKEN_MIGRATION` frames.
    pub topic: String,
}

impl WsBroadcastTokenMigrationEvent {
    pub fn builder() -> WsBroadcastTokenMigrationEventBuilder {
        <WsBroadcastTokenMigrationEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTokenMigrationEventBuilder {
    data: Option<TokenMigrationUpdate>,
    event: Option<WsBroadcastTokenMigrationEventEvent>,
    meta: Option<TokenTopicMeta>,
    topic: Option<String>,
}

impl WsBroadcastTokenMigrationEventBuilder {
    pub fn data(mut self, value: TokenMigrationUpdate) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTokenMigrationEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: TokenTopicMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTokenMigrationEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTokenMigrationEventBuilder::data)
    /// - [`event`](WsBroadcastTokenMigrationEventBuilder::event)
    /// - [`meta`](WsBroadcastTokenMigrationEventBuilder::meta)
    /// - [`topic`](WsBroadcastTokenMigrationEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTokenMigrationEvent, BuildError> {
        Ok(WsBroadcastTokenMigrationEvent {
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
