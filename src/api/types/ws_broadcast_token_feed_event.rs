pub use crate::prelude::*;

/// Live WebSocket broadcast frame for a `TOKEN_FEED` event containing a cursor-paginated snapshot of calls for the subscribed token feed topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTokenFeedEvent {
    /// Cursor-paginated response containing the token feed’s call records.
    pub data: TokenCallsResponse,
    /// Identifies this frame as a token-feed state broadcast.
    pub event: WsBroadcastTokenFeedEventEvent,
    /// Live-window metadata: `windowId` identifies the window, `endCursor` echoes the subscribed end selector independently of snapshot pagination, and `startCursor` appears only for fixed windows.
    pub meta: LivecursorWindowMeta,
    /// Token feed topic in the form `token:{chain}:{address}:feed`, where `{chain}` and `{address}` identify the subscribed token.
    pub topic: String,
}

impl WsBroadcastTokenFeedEvent {
    pub fn builder() -> WsBroadcastTokenFeedEventBuilder {
        <WsBroadcastTokenFeedEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTokenFeedEventBuilder {
    data: Option<TokenCallsResponse>,
    event: Option<WsBroadcastTokenFeedEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastTokenFeedEventBuilder {
    pub fn data(mut self, value: TokenCallsResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTokenFeedEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastTokenFeedEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTokenFeedEventBuilder::data)
    /// - [`event`](WsBroadcastTokenFeedEventBuilder::event)
    /// - [`meta`](WsBroadcastTokenFeedEventBuilder::meta)
    /// - [`topic`](WsBroadcastTokenFeedEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTokenFeedEvent, BuildError> {
        Ok(WsBroadcastTokenFeedEvent {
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
