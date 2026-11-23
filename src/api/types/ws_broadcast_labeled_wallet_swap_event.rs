pub use crate::prelude::*;

/// WebSocket message carrying `LABELED_WALLET_SWAP` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastLabeledWalletSwapEvent {
    pub data: Vec<LabeledWalletSwap>,
    /// Event type. Always `LABELED_WALLET_SWAP`.
    pub event: WsBroadcastLabeledWalletSwapEventEvent,
    /// Labeled-wallet swap topic: `wallets:feed` or `wallets:personal`, with the canonical filter suffix echoed when subscribed with params.
    pub topic: String,
}

impl WsBroadcastLabeledWalletSwapEvent {
    pub fn builder() -> WsBroadcastLabeledWalletSwapEventBuilder {
        <WsBroadcastLabeledWalletSwapEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastLabeledWalletSwapEventBuilder {
    data: Option<Vec<LabeledWalletSwap>>,
    event: Option<WsBroadcastLabeledWalletSwapEventEvent>,
    topic: Option<String>,
}

impl WsBroadcastLabeledWalletSwapEventBuilder {
    pub fn data(mut self, value: Vec<LabeledWalletSwap>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsBroadcastLabeledWalletSwapEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastLabeledWalletSwapEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsBroadcastLabeledWalletSwapEventBuilder::data)
    /// - [`event`](WsBroadcastLabeledWalletSwapEventBuilder::event)
    /// - [`topic`](WsBroadcastLabeledWalletSwapEventBuilder::topic)
    pub fn build(self) -> Result<WsBroadcastLabeledWalletSwapEvent, BuildError> {
        Ok(WsBroadcastLabeledWalletSwapEvent {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            event: self
                .event
                .ok_or_else(|| BuildError::missing_field("event"))?,
            topic: self
                .topic
                .ok_or_else(|| BuildError::missing_field("topic"))?,
        })
    }
}
