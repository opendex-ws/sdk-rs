pub use crate::prelude::*;

/// Asynchronous WebSocket frame emitted for an authenticated user's `user:profile` subscription. The frame uses topic `user:{userId}`, sets `event` to `USER_PROFILE`, carries the latest profile snapshot in `data`, and includes subscription-window metadata in `meta`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastUserProfileEvent {
    /// Latest profile snapshot for the authenticated user, including identity, trading and PnL statistics, social counts, follow flags, daily multiplier data, and the 30-day profit chart.
    pub data: ProfileResponse,
    /// The fixed event name `USER_PROFILE`, identifying a frame that carries the authenticated user's profile snapshot.
    pub event: WsBroadcastUserProfileEventEvent,
    /// Metadata identifying the fixed profile subscription window. `windowId` is opaque, `endCursor` is an empty string, and `startCursor` is omitted. Profile subscriptions do not accept cursor parameters.
    pub meta: LivecursorWindowMeta,
    /// The authenticated user's WebSocket topic, formatted as `user:{userId}`, where `userId` is a UUID.
    pub topic: String,
}

impl WsBroadcastUserProfileEvent {
    pub fn builder() -> WsBroadcastUserProfileEventBuilder {
        <WsBroadcastUserProfileEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastUserProfileEventBuilder {
    data: Option<ProfileResponse>,
    event: Option<WsBroadcastUserProfileEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastUserProfileEventBuilder {
    pub fn data(mut self, value: ProfileResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastUserProfileEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastUserProfileEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastUserProfileEventBuilder::data)
    /// - [`event`](WsBroadcastUserProfileEventBuilder::event)
    /// - [`meta`](WsBroadcastUserProfileEventBuilder::meta)
    /// - [`topic`](WsBroadcastUserProfileEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastUserProfileEvent, BuildError> {
        Ok(WsBroadcastUserProfileEvent {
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
