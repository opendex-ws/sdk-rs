pub use crate::prelude::*;

/// Authenticated WebSocket frame containing the current page of the user's favourite tokens.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastUserFavouritesEvent {
    /// Current cursor page of the authenticated user's favourite tokens, with up to 50 entries and pagination metadata.
    pub data: UserFavouritesResponse,
    /// Always `USER_FAVOURITES` for this broadcast frame.
    pub event: WsBroadcastUserFavouritesEventEvent,
    /// Metadata identifying the subscribed live data window and its end selector.
    pub meta: LivecursorWindowMeta,
    /// Identifies the authenticated user's favourites live-cursor stream. Always `user:favourites`; subscribing requires authentication. `USER_FAVOURITES` frames emit the subscribed window's base topic.
    pub topic: WsBroadcastUserFavouritesEventTopic,
}

impl WsBroadcastUserFavouritesEvent {
    pub fn builder() -> WsBroadcastUserFavouritesEventBuilder {
        <WsBroadcastUserFavouritesEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastUserFavouritesEventBuilder {
    data: Option<UserFavouritesResponse>,
    event: Option<WsBroadcastUserFavouritesEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<WsBroadcastUserFavouritesEventTopic>,
}

impl WsBroadcastUserFavouritesEventBuilder {
    pub fn data(mut self, value: UserFavouritesResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastUserFavouritesEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: LivecursorWindowMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: WsBroadcastUserFavouritesEventTopic) -> Self {
        self.topic = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastUserFavouritesEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastUserFavouritesEventBuilder::data)
    /// - [`event`](WsBroadcastUserFavouritesEventBuilder::event)
    /// - [`meta`](WsBroadcastUserFavouritesEventBuilder::meta)
    /// - [`topic`](WsBroadcastUserFavouritesEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastUserFavouritesEvent, BuildError> {
        Ok(WsBroadcastUserFavouritesEvent {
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
