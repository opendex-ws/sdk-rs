pub use crate::prelude::*;

/// WebSocket message carrying `CHART_MARKERS` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsChartMarkersEventMessage {
    pub data: ChartMarker,
    /// Event type. Always `CHART_MARKERS`.
    pub event: WsChartMarkersEventMessageEvent,
    pub meta: TokenTopicMeta,
    /// Chart markers topic emitted as `token:{chain}:{address}:chart_markers`.
    pub topic: String,
}

impl WsChartMarkersEventMessage {
    pub fn builder() -> WsChartMarkersEventMessageBuilder {
        <WsChartMarkersEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsChartMarkersEventMessageBuilder {
    data: Option<ChartMarker>,
    event: Option<WsChartMarkersEventMessageEvent>,
    meta: Option<TokenTopicMeta>,
    topic: Option<String>,
}

impl WsChartMarkersEventMessageBuilder {
    pub fn data(mut self, value: ChartMarker) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsChartMarkersEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: TokenTopicMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsChartMarkersEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsChartMarkersEventMessageBuilder::data)
    /// - [`event`](WsChartMarkersEventMessageBuilder::event)
    /// - [`meta`](WsChartMarkersEventMessageBuilder::meta)
    /// - [`topic`](WsChartMarkersEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsChartMarkersEventMessage, BuildError> {
        Ok(WsChartMarkersEventMessage {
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
