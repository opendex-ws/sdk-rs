pub use crate::prelude::*;

/// WebSocket message carrying `FEE_ESTIMATE` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsFeeEstimateEventMessage {
    pub data: FeeEstimate,
    /// Event type. Always `FEE_ESTIMATE`.
    pub event: WsFeeEstimateEventMessageEvent,
    pub meta: ChainMeta,
    /// Per-chain fee-estimate topic emitted as `fee-estimate:{chain}`.
    pub topic: String,
}

impl WsFeeEstimateEventMessage {
    pub fn builder() -> WsFeeEstimateEventMessageBuilder {
        <WsFeeEstimateEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsFeeEstimateEventMessageBuilder {
    data: Option<FeeEstimate>,
    event: Option<WsFeeEstimateEventMessageEvent>,
    meta: Option<ChainMeta>,
    topic: Option<String>,
}

impl WsFeeEstimateEventMessageBuilder {
    pub fn data(mut self, value: FeeEstimate) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsFeeEstimateEventMessageEvent) -> Self {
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

    /// Consumes the builder and constructs a [`WsFeeEstimateEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsFeeEstimateEventMessageBuilder::data)
    /// - [`event`](WsFeeEstimateEventMessageBuilder::event)
    /// - [`meta`](WsFeeEstimateEventMessageBuilder::meta)
    /// - [`topic`](WsFeeEstimateEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsFeeEstimateEventMessage, BuildError> {
        Ok(WsFeeEstimateEventMessage {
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
