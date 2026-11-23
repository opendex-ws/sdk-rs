pub use crate::prelude::*;

/// WebSocket message carrying `CHART_MARKERS` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastChartMarkersEvent {
    /// The chart markers themselves.
    pub data: ChartMarker,
    /// Event type. Always `CHART_MARKERS`.
    pub event: WsBroadcastChartMarkersEventEvent,
    /// Which token and pair the markers belong to.
    pub meta: TokenTopicMeta,
    /// Chart markers topic emitted as `token:{chain}:{address}:chart_markers`.
    pub topic: String,
}

impl WsBroadcastChartMarkersEvent {
    pub fn builder() -> WsBroadcastChartMarkersEventBuilder {
        <WsBroadcastChartMarkersEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastChartMarkersEventBuilder {
    data: Option<ChartMarker>,
    event: Option<WsBroadcastChartMarkersEventEvent>,
    meta: Option<TokenTopicMeta>,
    topic: Option<String>,
}

impl WsBroadcastChartMarkersEventBuilder {
    pub fn data(mut self, value: ChartMarker) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastChartMarkersEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsBroadcastChartMarkersEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastChartMarkersEventBuilder::data)
    /// - [`event`](WsBroadcastChartMarkersEventBuilder::event)
    /// - [`meta`](WsBroadcastChartMarkersEventBuilder::meta)
    /// - [`topic`](WsBroadcastChartMarkersEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastChartMarkersEvent, BuildError> {
        Ok(WsBroadcastChartMarkersEvent {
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
