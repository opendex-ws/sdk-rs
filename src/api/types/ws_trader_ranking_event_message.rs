pub use crate::prelude::*;

/// WebSocket message carrying `TRADER_RANKING` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsTraderRankingEventMessage {
    pub data: TraderRankingResponse,
    /// Event type. Always `TRADER_RANKING`.
    pub event: WsTraderRankingEventMessageEvent,
    pub meta: LivecursorWindowMeta,
    /// Public trader ranking livecursor topic.
    pub topic: WsTraderRankingEventMessageTopic,
}

impl WsTraderRankingEventMessage {
    pub fn builder() -> WsTraderRankingEventMessageBuilder {
        <WsTraderRankingEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTraderRankingEventMessageBuilder {
    data: Option<TraderRankingResponse>,
    event: Option<WsTraderRankingEventMessageEvent>,
    meta: Option<LivecursorWindowMeta>,
    topic: Option<WsTraderRankingEventMessageTopic>,
}

impl WsTraderRankingEventMessageBuilder {
    pub fn data(mut self, value: TraderRankingResponse) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsTraderRankingEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: LivecursorWindowMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: WsTraderRankingEventMessageTopic) -> Self {
        self.topic = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsTraderRankingEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsTraderRankingEventMessageBuilder::data)
    /// - [`event`](WsTraderRankingEventMessageBuilder::event)
    /// - [`meta`](WsTraderRankingEventMessageBuilder::meta)
    /// - [`topic`](WsTraderRankingEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsTraderRankingEventMessage, BuildError> {
        Ok(WsTraderRankingEventMessage {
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
