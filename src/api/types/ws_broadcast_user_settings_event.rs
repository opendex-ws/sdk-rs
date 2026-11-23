pub use crate::prelude::*;

/// Asynchronous WebSocket frame carrying the authenticated user's complete current settings snapshot for the `USER_SETTINGS` event.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastUserSettingsEvent {
    /// Complete current public settings for the authenticated user, including creation and last-update timestamps. This is a snapshot rather than a partial update. If no settings row exists, or `anonymous` is absent, `null`, or not a boolean, `settings.anonymous` is `false`; when the row is missing, both timestamps use the current server time.
    pub data: SettingsResponse,
    /// Event discriminator for a user-settings broadcast. Always `USER_SETTINGS`.
    pub event: WsBroadcastUserSettingsEventEvent,
    /// Metadata identifying the subscribed live data window, including its identifier and end selector.
    pub meta: LivecursorWindowMeta,
    /// Authenticated user's WebSocket topic, formatted as `user:{userId}`. Use it to associate the frame with the authenticated account.
    pub topic: String,
}

impl WsBroadcastUserSettingsEvent {
    pub fn builder() -> WsBroadcastUserSettingsEventBuilder {
        <WsBroadcastUserSettingsEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastUserSettingsEventBuilder {
    data: Option<SettingsResponse>,
    event: Option<WsBroadcastUserSettingsEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastUserSettingsEventBuilder {
    pub fn data(mut self, value: SettingsResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastUserSettingsEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastUserSettingsEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastUserSettingsEventBuilder::data)
    /// - [`event`](WsBroadcastUserSettingsEventBuilder::event)
    /// - [`meta`](WsBroadcastUserSettingsEventBuilder::meta)
    /// - [`topic`](WsBroadcastUserSettingsEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastUserSettingsEvent, BuildError> {
        Ok(WsBroadcastUserSettingsEvent {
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
