pub use crate::prelude::*;

/// Live WebSocket frame for the `traders:ranking` subscription, with event `TRADER_RANKING`, the current trader-ranking snapshot in `data`, and subscription-window metadata in `meta`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTraderRankingEvent {
    /// Current trader-ranking snapshot for the subscription, including ranking items and cursor-pagination values. Its pagination cursor identifies the returned page or live-window tail and can be reused as the next subscription end cursor.
    pub data: TraderRankingResponse,
    /// Event identifier for this frame; always `TRADER_RANKING`.
    pub event: WsBroadcastTraderRankingEventEvent,
    /// Metadata identifying the trader-ranking subscription window and its subscribed end-cursor boundary. It includes the window ID and end cursor; the start cursor is omitted from trader-ranking broadcast frames. The subscription end cursor is distinct from the ranking snapshot’s pagination cursor.
    pub meta: LivecursorWindowMeta,
    /// Identifies the public trader-ranking live subscription; always `traders:ranking`.
    pub topic: WsBroadcastTraderRankingEventTopic,
}

impl WsBroadcastTraderRankingEvent {
    pub fn builder() -> WsBroadcastTraderRankingEventBuilder {
        <WsBroadcastTraderRankingEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTraderRankingEventBuilder {
    data: Option<TraderRankingResponse>,
    event: Option<WsBroadcastTraderRankingEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<WsBroadcastTraderRankingEventTopic>,
}

impl WsBroadcastTraderRankingEventBuilder {
    pub fn data(mut self, value: TraderRankingResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTraderRankingEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: LivecursorWindowMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: WsBroadcastTraderRankingEventTopic) -> Self {
        self.topic = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTraderRankingEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTraderRankingEventBuilder::data)
    /// - [`event`](WsBroadcastTraderRankingEventBuilder::event)
    /// - [`meta`](WsBroadcastTraderRankingEventBuilder::meta)
    /// - [`topic`](WsBroadcastTraderRankingEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTraderRankingEvent, BuildError> {
        Ok(WsBroadcastTraderRankingEvent {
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
