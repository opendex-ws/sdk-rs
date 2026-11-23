pub use crate::prelude::*;

/// Broadcast frame containing the current trader overview for a subscribed trader analytics topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTraderOverviewEvent {
    /// Overview snapshot for the subscribed chain and wallet over the selected `timeRange` (`ONE_DAY`, `SEVEN_DAY`, `THIRTY_DAY`, or `NINETY_DAY`). It includes wallet identity, balance when available, latest-swap timing, period statistics, and a PnL sparkline. No `TRADER_OVERVIEW` frame is emitted when no period PnL row exists for the selected range.
    pub data: TraderOverview,
    /// Event discriminator for trader overview WebSocket frames; always `TRADER_OVERVIEW`.
    pub event: WsBroadcastTraderOverviewEventEvent,
    /// Metadata for the active live-update subscription window. `windowId` identifies the resolved window; `endCursor` is an empty string, and `startCursor` is omitted because trader overview subscriptions have no cursor selectors.
    pub meta: LivecursorWindowMeta,
    /// Subscribed trader overview topic, formatted as `traders:{chain}:{wallet}:overview`, where `{chain}` is an uppercase supported symbol (`SOL` and `RH`) and `{wallet}` is the normalized trader wallet address.
    pub topic: String,
}

impl WsBroadcastTraderOverviewEvent {
    pub fn builder() -> WsBroadcastTraderOverviewEventBuilder {
        <WsBroadcastTraderOverviewEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTraderOverviewEventBuilder {
    data: Option<TraderOverview>,
    event: Option<WsBroadcastTraderOverviewEventEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsBroadcastTraderOverviewEventBuilder {
    pub fn data(mut self, value: TraderOverview) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastTraderOverviewEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastTraderOverviewEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastTraderOverviewEventBuilder::data)
    /// - [`event`](WsBroadcastTraderOverviewEventBuilder::event)
    /// - [`meta`](WsBroadcastTraderOverviewEventBuilder::meta)
    /// - [`topic`](WsBroadcastTraderOverviewEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastTraderOverviewEvent, BuildError> {
        Ok(WsBroadcastTraderOverviewEvent {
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
