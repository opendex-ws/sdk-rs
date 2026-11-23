pub use crate::prelude::*;

/// Broadcast frame containing an integration-only Custom Signals replacement window.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastCustomSignalWatchlistRankingEvent {
    pub data: CustomSignalWatchlistRankingResponse,
    /// Event type. Always `WATCHLIST_RANKING`.
    pub event: WsBroadcastCustomSignalWatchlistRankingEventEvent,
    pub meta: LivecursorWindowMeta,
    /// Custom Signals integration ranking topic.
    pub topic: String,
}

impl WsBroadcastCustomSignalWatchlistRankingEvent {
    pub fn builder() -> WsBroadcastCustomSignalWatchlistRankingEventBuilder {
        <WsBroadcastCustomSignalWatchlistRankingEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastCustomSignalWatchlistRankingEventBuilder {
    data: Option<CustomSignalWatchlistRankingResponse>,
    event: Option<WsBroadcastCustomSignalWatchlistRankingEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastCustomSignalWatchlistRankingEventBuilder {
    pub fn data(mut self, value: CustomSignalWatchlistRankingResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastCustomSignalWatchlistRankingEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastCustomSignalWatchlistRankingEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastCustomSignalWatchlistRankingEventBuilder::data)
    /// - [`event`](WsBroadcastCustomSignalWatchlistRankingEventBuilder::event)
    /// - [`meta`](WsBroadcastCustomSignalWatchlistRankingEventBuilder::meta)
    /// - [`topic`](WsBroadcastCustomSignalWatchlistRankingEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastCustomSignalWatchlistRankingEvent, BuildError> {
        Ok(WsBroadcastCustomSignalWatchlistRankingEvent {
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
