pub use crate::prelude::*;

/// Full-state WebSocket frame emitted for the `WATCHLIST_SOURCES` event. It identifies the subscribed source-catalog topic, carries the corresponding source snapshot and cursor pagination in `data`, and includes subscription-window metadata in `meta`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastWatchlistSourcesEvent {
    /// Complete watchlist source catalog for this broadcast, including source items and cursor-pagination fields.
    pub data: WatchlistSourcesResponse,
    /// Event discriminator for this WebSocket broadcast. Always `WATCHLIST_SOURCES`; use it to identify the frame before interpreting its data.
    pub event: WsBroadcastWatchlistSourcesEventEvent,
    /// Metadata for the live source-catalog subscription window, including its identifier and the cursor marking the subscribed end of the window.
    pub meta: LivecursorWindowMeta,
    /// Subscription topic identifying a watchlist source-catalog or ranking snapshot: `watchlist:sources:{family}` or `watchlist:ranking:{family}`, where `family` is `all`, `callers`, `tg`, `lists`, or `wallets`. `callers` is public; `tg`, `lists`, and `wallets` require authentication. `all` is public for caller data and includes the authenticated user's other families when authenticated.
    pub topic: String,
}

impl WsBroadcastWatchlistSourcesEvent {
    pub fn builder() -> WsBroadcastWatchlistSourcesEventBuilder {
        <WsBroadcastWatchlistSourcesEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastWatchlistSourcesEventBuilder {
    data: Option<WatchlistSourcesResponse>,
    event: Option<WsBroadcastWatchlistSourcesEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastWatchlistSourcesEventBuilder {
    pub fn data(mut self, value: WatchlistSourcesResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastWatchlistSourcesEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastWatchlistSourcesEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastWatchlistSourcesEventBuilder::data)
    /// - [`event`](WsBroadcastWatchlistSourcesEventBuilder::event)
    /// - [`meta`](WsBroadcastWatchlistSourcesEventBuilder::meta)
    /// - [`topic`](WsBroadcastWatchlistSourcesEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastWatchlistSourcesEvent, BuildError> {
        Ok(WsBroadcastWatchlistSourcesEvent {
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
