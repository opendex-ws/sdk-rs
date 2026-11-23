pub use crate::prelude::*;

/// Authenticated WebSocket broadcast envelope carrying the user's current Telegram session status.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastUserTgStatusEvent {
    /// Current Telegram session status. `loggedIn` is `true` when the user's Telegram session is connected and `false` otherwise.
    pub data: TgLoginStatusResponse,
    /// Fixed event name `USER_TG_STATUS` for Telegram session status broadcasts.
    pub event: WsBroadcastUserTgStatusEventEvent,
    /// Metadata for the live subscription window associated with this broadcast, including its window identifier and subscribed end cursor.
    pub meta: LivecursorWindowMeta,
    /// Authenticated user's private topic for this broadcast, formatted as `user:{userId}`, where `userId` is the user's 36-character hyphenated hexadecimal UUID.
    pub topic: String,
}

impl WsBroadcastUserTgStatusEvent {
    pub fn builder() -> WsBroadcastUserTgStatusEventBuilder {
        <WsBroadcastUserTgStatusEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastUserTgStatusEventBuilder {
    data: Option<TgLoginStatusResponse>,
    event: Option<WsBroadcastUserTgStatusEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastUserTgStatusEventBuilder {
    pub fn data(mut self, value: TgLoginStatusResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastUserTgStatusEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: LivecursorWindowMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastUserTgStatusEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastUserTgStatusEventBuilder::data)
    /// - [`event`](WsBroadcastUserTgStatusEventBuilder::event)
    /// - [`meta`](WsBroadcastUserTgStatusEventBuilder::meta)
    /// - [`topic`](WsBroadcastUserTgStatusEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastUserTgStatusEvent, BuildError> {
        Ok(WsBroadcastUserTgStatusEvent {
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
