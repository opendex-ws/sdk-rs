pub use crate::prelude::*;

/// WebSocket state envelope for USER_TRADES frames sent to the authenticated user. The topic selects active (trades:active) or completed (trades:completed) trades, and data contains the corresponding trade-page response.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastUserTradesEvent {
    /// Trade-page data for the subscribed topic: active trades when topic is trades:active, or completed trades when topic is trades:completed.
    pub data: UserTradesLivecursorResponse,
    /// Constant event discriminator for this frame; always `USER_TRADES`.
    pub event: WsBroadcastUserTradesEventEvent,
    /// Metadata for the live trade subscription window, including its window identifier and subscribed end cursor.
    pub meta: LivecursorWindowMeta,
    /// Authenticated WebSocket trade-list topic. Only `trades:active` and `trades:completed` are accepted, representing active and completed trades, respectively. Both support livecursor window parameters, and the emitted topic is the base topic for the authenticated user's trade-list window.
    pub topic: String,
}

impl WsBroadcastUserTradesEvent {
    pub fn builder() -> WsBroadcastUserTradesEventBuilder {
        <WsBroadcastUserTradesEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastUserTradesEventBuilder {
    data: Option<UserTradesLivecursorResponse>,
    event: Option<WsBroadcastUserTradesEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastUserTradesEventBuilder {
    pub fn data(mut self, value: UserTradesLivecursorResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastUserTradesEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastUserTradesEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastUserTradesEventBuilder::data)
    /// - [`event`](WsBroadcastUserTradesEventBuilder::event)
    /// - [`meta`](WsBroadcastUserTradesEventBuilder::meta)
    /// - [`topic`](WsBroadcastUserTradesEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastUserTradesEvent, BuildError> {
        Ok(WsBroadcastUserTradesEvent {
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
