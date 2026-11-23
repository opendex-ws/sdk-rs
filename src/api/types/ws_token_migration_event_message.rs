pub use crate::prelude::*;

/// WebSocket message carrying `TOKEN_MIGRATION` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTokenMigrationEventMessage {
    pub data: TokenMigrationUpdate,
    /// Event type. Always `TOKEN_MIGRATION`.
    pub event: WsTokenMigrationEventMessageEvent,
    pub meta: TokenTopicMeta,
    /// Token migration topic emitted as `token:{chain}:{address}:migration`.
    pub topic: String,
}

impl WsTokenMigrationEventMessage {
    pub fn builder() -> WsTokenMigrationEventMessageBuilder {
        <WsTokenMigrationEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTokenMigrationEventMessageBuilder {
    data: Option<TokenMigrationUpdate>,
    event: Option<WsTokenMigrationEventMessageEvent>,
    meta: Option<TokenTopicMeta>,
    topic: Option<String>,
}

impl WsTokenMigrationEventMessageBuilder {
    pub fn data(mut self, value: TokenMigrationUpdate) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsTokenMigrationEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsTokenMigrationEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsTokenMigrationEventMessageBuilder::data)
    /// - [`event`](WsTokenMigrationEventMessageBuilder::event)
    /// - [`meta`](WsTokenMigrationEventMessageBuilder::meta)
    /// - [`topic`](WsTokenMigrationEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsTokenMigrationEventMessage, BuildError> {
        Ok(WsTokenMigrationEventMessage {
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
