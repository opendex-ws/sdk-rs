pub use crate::prelude::*;

/// Broadcast frame containing an integration-only Custom Signals replacement window.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastCustomSignalWatchlistFeedEvent {
    pub data: CustomSignalWatchlistFeedResponse,
    /// Event type. Always `WATCHLIST_FEED`.
    pub event: WsBroadcastCustomSignalWatchlistFeedEventEvent,
    pub meta: LivecursorWindowMeta,
    /// Custom Signals integration feed topic.
    pub topic: String,
}

impl WsBroadcastCustomSignalWatchlistFeedEvent {
    pub fn builder() -> WsBroadcastCustomSignalWatchlistFeedEventBuilder {
        <WsBroadcastCustomSignalWatchlistFeedEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastCustomSignalWatchlistFeedEventBuilder {
    data: Option<CustomSignalWatchlistFeedResponse>,
    event: Option<WsBroadcastCustomSignalWatchlistFeedEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastCustomSignalWatchlistFeedEventBuilder {
    pub fn data(mut self, value: CustomSignalWatchlistFeedResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastCustomSignalWatchlistFeedEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastCustomSignalWatchlistFeedEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastCustomSignalWatchlistFeedEventBuilder::data)
    /// - [`event`](WsBroadcastCustomSignalWatchlistFeedEventBuilder::event)
    /// - [`meta`](WsBroadcastCustomSignalWatchlistFeedEventBuilder::meta)
    /// - [`topic`](WsBroadcastCustomSignalWatchlistFeedEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastCustomSignalWatchlistFeedEvent, BuildError> {
        Ok(WsBroadcastCustomSignalWatchlistFeedEvent {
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
