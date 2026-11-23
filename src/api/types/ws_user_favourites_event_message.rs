pub use crate::prelude::*;

/// WebSocket message carrying `USER_FAVOURITES` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsUserFavouritesEventMessage {
    pub data: UserFavouritesResponse,
    /// Event type. Always `USER_FAVOURITES`.
    pub event: WsUserFavouritesEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Authenticated user's favourites topic.
    pub topic: WsUserFavouritesEventMessageTopic,
}

impl WsUserFavouritesEventMessage {
    pub fn builder() -> WsUserFavouritesEventMessageBuilder {
        <WsUserFavouritesEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsUserFavouritesEventMessageBuilder {
    data: Option<UserFavouritesResponse>,
    event: Option<WsUserFavouritesEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<WsUserFavouritesEventMessageTopic>,
}

impl WsUserFavouritesEventMessageBuilder {
    pub fn data(mut self, value: UserFavouritesResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsUserFavouritesEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: LivecursorWindowMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: WsUserFavouritesEventMessageTopic) -> Self {
        self.topic = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsUserFavouritesEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsUserFavouritesEventMessageBuilder::data)
    /// - [`event`](WsUserFavouritesEventMessageBuilder::event)
    /// - [`meta`](WsUserFavouritesEventMessageBuilder::meta)
    /// - [`topic`](WsUserFavouritesEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsUserFavouritesEventMessage, BuildError> {
        Ok(WsUserFavouritesEventMessage {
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
