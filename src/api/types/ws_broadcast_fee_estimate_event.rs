pub use crate::prelude::*;

/// WebSocket message carrying `FEE_ESTIMATE` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastFeeEstimateEvent {
    /// The fee estimate itself.
    pub data: FeeEstimate,
    /// Event type. Always `FEE_ESTIMATE`.
    pub event: WsBroadcastFeeEstimateEventEvent,
    /// Which chain the estimate applies to.
    pub meta: ChainMeta,
    /// Per-chain fee-estimate topic emitted as `fee-estimate:{chain}`.
    pub topic: String,
}

impl WsBroadcastFeeEstimateEvent {
    pub fn builder() -> WsBroadcastFeeEstimateEventBuilder {
        <WsBroadcastFeeEstimateEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastFeeEstimateEventBuilder {
    data: Option<FeeEstimate>,
    event: Option<WsBroadcastFeeEstimateEventEvent>,
    meta: Option<ChainMeta>,
    topic: Option<String>,
}

impl WsBroadcastFeeEstimateEventBuilder {
    pub fn data(mut self, value: FeeEstimate) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastFeeEstimateEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn meta(mut self, value: ChainMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastFeeEstimateEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastFeeEstimateEventBuilder::data)
    /// - [`event`](WsBroadcastFeeEstimateEventBuilder::event)
    /// - [`meta`](WsBroadcastFeeEstimateEventBuilder::meta)
    /// - [`topic`](WsBroadcastFeeEstimateEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastFeeEstimateEvent, BuildError> {
        Ok(WsBroadcastFeeEstimateEvent {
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
