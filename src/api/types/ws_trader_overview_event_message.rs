pub use crate::prelude::*;

/// WebSocket message carrying `TRADER_OVERVIEW` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTraderOverviewEventMessage {
    pub data: TraderOverview,
    /// Event type. Always `TRADER_OVERVIEW`.
    pub event: WsTraderOverviewEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Public exact-key trader analytics livecursor topic.
    pub topic: String,
}

impl WsTraderOverviewEventMessage {
    pub fn builder() -> WsTraderOverviewEventMessageBuilder {
        <WsTraderOverviewEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTraderOverviewEventMessageBuilder {
    data: Option<TraderOverview>,
    event: Option<WsTraderOverviewEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<String>,
}

impl WsTraderOverviewEventMessageBuilder {
    pub fn data(mut self, value: TraderOverview) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsTraderOverviewEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsTraderOverviewEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsTraderOverviewEventMessageBuilder::data)
    /// - [`event`](WsTraderOverviewEventMessageBuilder::event)
    /// - [`meta`](WsTraderOverviewEventMessageBuilder::meta)
    /// - [`topic`](WsTraderOverviewEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsTraderOverviewEventMessage, BuildError> {
        Ok(WsTraderOverviewEventMessage {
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
