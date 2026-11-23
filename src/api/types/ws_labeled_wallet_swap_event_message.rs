pub use crate::prelude::*;

/// WebSocket message carrying `LABELED_WALLET_SWAP` event data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsLabeledWalletSwapEventMessage {
    pub data: Vec<LabeledWalletSwap>,
    /// Event type. Always `LABELED_WALLET_SWAP`.
    pub event: WsLabeledWalletSwapEventMessageEvent,
    /// Labeled-wallet swap topic: `wallets:feed` or `wallets:personal`, with the canonical filter suffix echoed when subscribed with params.
    pub topic: String,
}

impl WsLabeledWalletSwapEventMessage {
    pub fn builder() -> WsLabeledWalletSwapEventMessageBuilder {
        <WsLabeledWalletSwapEventMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsLabeledWalletSwapEventMessageBuilder {
    data: Option<Vec<LabeledWalletSwap>>,
    event: Option<WsLabeledWalletSwapEventMessageEvent>,
    topic: Option<String>,
}

impl WsLabeledWalletSwapEventMessageBuilder {
    pub fn data(mut self, value: Vec<LabeledWalletSwap>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: WsLabeledWalletSwapEventMessageEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsLabeledWalletSwapEventMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](WsLabeledWalletSwapEventMessageBuilder::data)
    /// - [`event`](WsLabeledWalletSwapEventMessageBuilder::event)
    /// - [`topic`](WsLabeledWalletSwapEventMessageBuilder::topic)
    pub fn build(self) -> Result<WsLabeledWalletSwapEventMessage, BuildError> {
        Ok(WsLabeledWalletSwapEventMessage {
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
